//! Synthetic proposal lifecycle. No AI calls or external transfer.
use crate::{rights::{Action, Registry}, scope::Scope, writing::{ChapterId, Project, Error as WritingError, HISTORY_BYTES}};
use std::{collections::BTreeSet, ops::Range};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Pending, Accepted, Rejected }
#[derive(Debug, PartialEq, Eq)]
pub enum Error { Writing(WritingError), Denied, ForeignRegistry, StaleRights, Closed, TooLarge }

/// Non-cloneable proposal; the caller must supply complete source lineage.
/// Empty inputs mean manuscript-only, not unknown provenance.
pub struct Proposal {
    registry: Scope,
    rights_revision: u64,
    chapter: ChapterId,
    revision: u64,
    range: Range<usize>,
    before: String,
    after: String,
    sources: BTreeSet<String>,
    state: State,
}

// Debug deliberately omits manuscript, replacement and source identifiers.
impl std::fmt::Debug for Proposal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Proposal").field("state", &self.state).finish_non_exhaustive()
    }
}

fn permits(registry: &Registry, sources: &BTreeSet<String>) -> bool {
    sources.iter().all(|s| registry.allowed(s, Action::Read)
        && registry.allowed(s, Action::Analyze) && registry.allowed(s, Action::Extract))
}

impl Proposal {
    pub fn new(project: &Project, registry: &Registry, chapter: ChapterId, revision: u64,
        range: Range<usize>, after: String, sources: BTreeSet<String>) -> Result<Self, Error> {
        let c = project.chapter(chapter).ok_or(Error::Writing(WritingError::UnknownChapter))?;
        if c.revision() != revision { return Err(Error::Writing(WritingError::Conflict { actual: c.revision() })); }
        let before = crate::text::slice(c.text(), range.clone()).map_err(|_| Error::Writing(WritingError::InvalidRange))?;
        if before.len().checked_add(after.capacity()).filter(|n| *n <= HISTORY_BYTES).is_none() {
            return Err(Error::TooLarge);
        }
        if !permits(registry, &sources) {
            return Err(Error::Denied);
        }
        let before = before.to_owned();
        if before.capacity().checked_add(after.capacity()).filter(|n| *n <= HISTORY_BYTES).is_none() {
            return Err(Error::TooLarge);
        }
        Ok(Self { registry: registry.scope(), rights_revision: registry.rights_revision(), chapter, revision, range, before, after, sources, state: State::Pending })
    }

    pub fn state(&self) -> State { self.state }
    fn check(&self, project: &Project, registry: &Registry) -> Result<(), Error> {
        if self.state != State::Pending { return Err(Error::Closed); }
        if self.registry != registry.scope() { return Err(Error::ForeignRegistry); }
        let c = project.chapter(self.chapter).ok_or(Error::Writing(WritingError::UnknownChapter))?;
        if c.revision() != self.revision { return Err(Error::Writing(WritingError::Conflict { actual: c.revision() })); }
        if !permits(registry, &self.sources) { return Err(Error::Denied); }
        // ponytail: one conservative registry revision, not per-source invalidation.
        if !self.sources.is_empty() && self.rights_revision != registry.rights_revision() {
            return Err(Error::StaleRights);
        }
        Ok(())
    }
    pub fn preview<'a>(&'a self, project: &'a Project, registry: &'a Registry) -> Result<(&'a str, &'a str), Error> {
        self.check(project, registry)?;
        Ok((&self.before, &self.after))
    }
    /// Trusted UI invokes only after explicit user approval. Recheck at commit.
    pub fn accept(&mut self, project: &mut Project, registry: &Registry) -> Result<u64, Error> {
        self.check(project, registry)?;
        let next = project.edit_range(self.chapter, self.revision, self.range.clone(), &self.after).map_err(Error::Writing)?;
        self.close(State::Accepted);
        Ok(next)
    }
    pub fn reject(&mut self) -> Result<(), Error> {
        if self.state != State::Pending { return Err(Error::Closed); }
        self.close(State::Rejected);
        Ok(())
    }
    // Release owned payloads after terminal transition; not secure erasure.
    fn close(&mut self, state: State) {
        self.before = String::new();
        self.after = String::new();
        self.sources.clear();
        self.state = state;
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

    fn add_permitted(r: &mut Registry, id: &str) {
        r.add_source(id.into(), Source { kind: SourceKind::Own, origin: "synthetic".into(),
            edition: "1".into(), jurisdiction: "test".into(), evidence: "test".into() }).unwrap();
        for action in [Action::Read, Action::Analyze, Action::Extract] {
            r.grant(id, action, "test".into()).unwrap();
        }
    }

    #[test]
    fn regrant_does_not_reactivate_old_proposal() {
        let (mut p,mut r,id) = fixture();
        add_permitted(&mut r, "s");
        let sources = BTreeSet::from(["s".to_owned()]);
        let mut x = Proposal::new(&p,&r,id,1,0..3,"x".into(),sources.clone()).unwrap();
        r.revoke("s",Action::Read).unwrap();
        assert_eq!(x.accept(&mut p,&r),Err(Error::Denied));
        r.grant("s",Action::Read,"test".into()).unwrap();
        assert_eq!(x.preview(&p,&r),Err(Error::StaleRights));
        assert_eq!(x.accept(&mut p,&r),Err(Error::StaleRights));
        assert_eq!(p.chapter(id).unwrap().text(),"ế漢");
        assert_eq!(p.chapter(id).unwrap().revision(),1);
        let mut fresh = Proposal::new(&p,&r,id,1,0..3,"x".into(),sources).unwrap();
        assert_eq!(fresh.accept(&mut p,&r),Ok(2));
    }

    #[test]
    fn unrelated_grant_invalidates_only_source_using_proposals() {
        let (mut p,mut r,id) = fixture();
        add_permitted(&mut r, "s");
        let mut x = Proposal::new(&p,&r,id,1,0..3,"x".into(),BTreeSet::from(["s".to_owned()])).unwrap();
        let mut local = proposal(&p,&r,id);
        add_permitted(&mut r, "other");
        assert_eq!(x.accept(&mut p,&r),Err(Error::StaleRights));
        assert_eq!(local.accept(&mut p,&r),Ok(2));
    }

    #[test]
    fn transitive_withdrawal_blocks_proposal() {
        let (mut p,mut r,id) = fixture();
        add_permitted(&mut r, "root");
        r.add_artifact("derived".into(),crate::rights::ArtifactKind::Extract,BTreeSet::from(["root".to_owned()])).unwrap();
        for a in [Action::Read,Action::Analyze,Action::Extract] { r.grant("derived",a,"test".into()).unwrap(); }
        let mut x = Proposal::new(&p,&r,id,1,0..3,"x".into(),BTreeSet::from(["derived".to_owned()])).unwrap();
        r.withdraw("root").unwrap();
        assert_eq!(x.preview(&p,&r),Err(Error::Denied));
        assert_eq!(x.accept(&mut p,&r),Err(Error::Denied));
        assert_eq!(p.chapter(id).unwrap().revision(),1);
    }

    #[test]
    fn proposal_debug_omits_sensitive_fields() {
        let (p,mut r,id) = fixture();
        add_permitted(&mut r, "private-source-marker");
        let x = Proposal::new(&p,&r,id,1,0..3,"private-replacement-marker".into(),BTreeSet::from(["private-source-marker".to_owned()])).unwrap();
        let debug = format!("{x:?}");
        assert!(!debug.contains("ế"));
        assert!(!debug.contains("private-replacement-marker"));
        assert!(!debug.contains("private-source-marker"));
        assert!(debug.contains("Pending"));
    }

    #[test]
    fn oversized_retained_capacity_rejected() {
        let (p,r,id) = fixture();
        let mut after = String::with_capacity(HISTORY_BYTES + 1);
        after.push('x');
        assert_eq!(Proposal::new(&p,&r,id,1,0..3,after,BTreeSet::new()).unwrap_err(),Error::TooLarge);
    }

    #[test]
    fn terminal_proposals_release_payloads() {
        let (mut p,mut r,id) = fixture();
        add_permitted(&mut r, "s");
        for accept in [false, true] {
            let mut x = Proposal::new(&p,&r,id,1,0..3,"x".into(),BTreeSet::from(["s".to_owned()])).unwrap();
            if accept { assert_eq!(x.accept(&mut p,&r),Ok(2)); }
            else { x.reject().unwrap(); }
            assert_eq!(x.before.capacity(),0);
            assert_eq!(x.after.capacity(),0);
            assert!(x.sources.is_empty());
            assert_eq!(x.preview(&p,&r),Err(Error::Closed));
        }
    }
}
