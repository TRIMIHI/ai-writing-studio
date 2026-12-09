//! Synthetic proposal lifecycle. No AI calls or external transfer.
use crate::{rights::{Action, Registry}, scope::Scope, writing::{ChapterId, Project, Error as WritingError, HISTORY_BYTES}};
use std::{collections::BTreeSet, ops::Range};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Pending, Accepted, Rejected }
#[derive(Debug, PartialEq, Eq)]
pub enum Error { Writing(WritingError), Denied, ForeignRegistry, Closed, TooLarge }

/// Non-cloneable proposal; the caller must supply complete source lineage.
/// Empty inputs mean manuscript-only, not unknown provenance.
#[derive(Debug)]
pub struct Proposal {
    registry: Scope,
    chapter: ChapterId,
    revision: u64,
    range: Range<usize>,
    before: String,
    after: String,
    sources: BTreeSet<String>,
    state: State,
}

impl Proposal {
    pub fn new(project: &Project, registry: &Registry, chapter: ChapterId, revision: u64,
        range: Range<usize>, after: String, sources: BTreeSet<String>) -> Result<Self, Error> {
        let c = project.chapter(chapter).ok_or(Error::Writing(WritingError::UnknownChapter))?;
        if c.revision() != revision { return Err(Error::Writing(WritingError::Conflict { actual: c.revision() })); }
        let before = crate::text::slice(c.text(), range.clone()).map_err(|_| Error::Writing(WritingError::InvalidRange))?;
        if before.len().checked_add(after.len()).filter(|n| *n <= HISTORY_BYTES).is_none() {
            return Err(Error::TooLarge);
        }
        if !sources.iter().all(|s| registry.allowed(s, Action::Read) && registry.allowed(s, Action::Analyze) && registry.allowed(s, Action::Extract)) {
            return Err(Error::Denied);
        }
        Ok(Self { registry: registry.scope(), chapter, revision, range, before: before.into(), after, sources, state: State::Pending })
    }

    pub fn state(&self) -> State { self.state }
    fn check(&self, project: &Project, registry: &Registry) -> Result<(), Error> {
        if self.state != State::Pending { return Err(Error::Closed); }
        if self.registry != registry.scope() { return Err(Error::ForeignRegistry); }
        let c = project.chapter(self.chapter).ok_or(Error::Writing(WritingError::UnknownChapter))?;
        if c.revision() != self.revision { return Err(Error::Writing(WritingError::Conflict { actual: c.revision() })); }
        if !self.sources.iter().all(|s| registry.allowed(s, Action::Read) && registry.allowed(s, Action::Analyze) && registry.allowed(s, Action::Extract)) {
            return Err(Error::Denied);
        }
        Ok(())
    }
    pub fn preview<'a>(&'a self, project: &Project, registry: &Registry) -> Result<(&'a str, &'a str), Error> {
        self.check(project, registry)?;
        Ok((&self.before, &self.after))
    }
    /// Trusted UI invokes only after explicit user approval. Recheck at commit.
    pub fn accept(&mut self, project: &mut Project, registry: &Registry) -> Result<u64, Error> {
        self.check(project, registry)?;
        let next = project.edit_range(self.chapter, self.revision, self.range.clone(), &self.after).map_err(Error::Writing)?;
        self.state = State::Accepted;
        Ok(next)
    }
    pub fn reject(&mut self) -> Result<(), Error> {
        if self.state != State::Pending { return Err(Error::Closed); }
        self.state = State::Rejected;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rights::{Source, SourceKind};
    fn fixture() -> (Project, Registry, ChapterId) {
        let mut p = Project::new("Synthetic".into()).unwrap();
        let id = p.add_chapter("A".into()).unwrap();
        p.replace_text(id, 0, "ế漢".into()).unwrap();
        (p, Registry::new().unwrap(), id)
    }
    fn proposal(p: &Project, r: &Registry, id: ChapterId) -> Proposal {
        Proposal::new(p, r, id, 1, 0..3, "日".into(), BTreeSet::new()).unwrap()
    }
    #[test]
    fn preview_accept_undo_redo_once() {
        let (mut p,r,id) = fixture();
        let mut x = proposal(&p,&r,id);
        assert_eq!(x.preview(&p,&r), Ok(("ế","日")));
        assert_eq!(p.chapter(id).unwrap().text(),"ế漢");
        assert_eq!(x.accept(&mut p,&r), Ok(2));
        assert_eq!(x.state(), State::Accepted);
        assert_eq!(x.accept(&mut p,&r), Err(Error::Closed));
        assert_eq!(p.undo(id,2), Ok(3));
        assert_eq!(p.chapter(id).unwrap().text(),"ế漢");
        assert_eq!(p.redo(id,3), Ok(4));
        assert_eq!(p.chapter(id).unwrap().text(),"日漢");
    }
    #[test]
    fn reject_is_terminal() {
        let (mut p,r,id) = fixture();
        let mut x = proposal(&p,&r,id);
        x.reject().unwrap();
        assert_eq!(x.accept(&mut p,&r), Err(Error::Closed));
        assert_eq!(x.reject(), Err(Error::Closed));
        assert_eq!(p.chapter(id).unwrap().revision(),1);
    }
    #[test]
    fn stale_even_after_undo() {
        let (mut p,r,id) = fixture();
        let mut x = proposal(&p,&r,id);
        p.replace_text(id,1,"other".into()).unwrap();
        p.undo(id,2).unwrap();
        assert_eq!(x.accept(&mut p,&r), Err(Error::Writing(WritingError::Conflict {actual:3})));
        assert_eq!(x.state(), State::Pending);
    }
    #[test]
    fn foreign_project_and_registry() {
        let (p,r,id) = fixture();
        let (mut q,s,_) = fixture();
        let mut x = proposal(&p,&r,id);
        assert_eq!(x.accept(&mut q,&s), Err(Error::ForeignRegistry));
        assert_eq!(x.accept(&mut q,&r), Err(Error::Writing(WritingError::UnknownChapter)));
    }
    #[test]
    fn revoked_source_blocks_preview_and_accept() {
        let (mut p,mut r,id) = fixture();
        r.add_source("s".into(), Source {kind:SourceKind::Own,origin:"synthetic".into(),edition:"1".into(),jurisdiction:"test".into(),evidence:"test".into()}).unwrap();
        let sources = BTreeSet::from(["s".to_owned()]);
        assert_eq!(Proposal::new(&p,&r,id,1,0..3,"x".into(),sources.clone()).unwrap_err(),Error::Denied);
        for a in [Action::Read,Action::Analyze,Action::Extract] { r.grant("s",a,"test".into()).unwrap(); }
        let mut x = Proposal::new(&p,&r,id,1,0..3,"x".into(),sources).unwrap();
        r.revoke("s",Action::Extract).unwrap();
        assert_eq!(x.preview(&p,&r),Err(Error::Denied));
        assert_eq!(x.accept(&mut p,&r),Err(Error::Denied));
        assert_eq!(p.chapter(id).unwrap().revision(),1);
    }
    #[test]
    fn invalid_unicode_and_size() {
        let (p,r,id) = fixture();
        assert_eq!(Proposal::new(&p,&r,id,1,1..3,"x".into(),BTreeSet::new()).unwrap_err(),Error::Writing(WritingError::InvalidRange));
        assert_eq!(Proposal::new(&p,&r,id,1,0..3,"x".repeat(HISTORY_BYTES),BTreeSet::new()).unwrap_err(),Error::TooLarge);
    }
    #[test]
    fn noop_accept_is_still_terminal() {
        let (mut p,r,id) = fixture();
        let mut x = Proposal::new(&p,&r,id,1,0..3,"ế".into(),BTreeSet::new()).unwrap();
        assert_eq!(x.accept(&mut p,&r),Ok(1));
        assert_eq!(x.accept(&mut p,&r),Err(Error::Closed));
    }
}
