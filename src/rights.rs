//! In-memory rights declarations, not legal verification or execution approval.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind { Own, Licensed, PublicDomain, Other }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action { Store, Read, Analyze, Extract, Train, Export }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind { Analysis, Extract, Dataset, Model }

#[derive(Debug, PartialEq, Eq)]
pub enum Error { InvalidMetadata, Duplicate, Unknown, Denied, EmptyParents }

pub struct Source {
    pub kind: SourceKind,
    pub origin: String,
    pub edition: String,
    pub jurisdiction: String,
    pub evidence: String,
}

impl std::fmt::Debug for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Source").field("kind", &self.kind).finish_non_exhaustive()
    }
}

struct Record {
    source: Option<Source>,
    artifact: Option<ArtifactKind>,
    parents: BTreeSet<String>,
    grants: BTreeMap<Action, String>,
    withdrawn: bool,
}

pub struct Registry {
    scope: crate::scope::Scope,
    records: BTreeMap<String, Record>,
    rights_revision: u64,
}

impl std::fmt::Debug for Registry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registry").field("record_count", &self.records.len()).finish_non_exhaustive()
    }
}

impl Registry {
    pub fn new() -> Option<Self> {
        Some(Self { scope: crate::scope::Scope::fresh()?, records: BTreeMap::new(), rights_revision: 0 })
    }
    pub(crate) fn scope(&self) -> crate::scope::Scope { self.scope }

    pub(crate) fn rights_revision(&self) -> u64 { self.rights_revision }

    pub fn add_source(&mut self, id: String, source: Source) -> Result<(), Error> {
        if id.trim().is_empty() || source.origin.trim().is_empty()
            || source.edition.trim().is_empty() {
            return Err(Error::InvalidMetadata);
        }
        if self.records.contains_key(&id) { return Err(Error::Duplicate); }
        self.records.insert(id, Record { source: Some(source), artifact: None,
            parents: BTreeSet::new(), grants: BTreeMap::new(), withdrawn: false });
        Ok(())
    }

    /// Trusted caller records explicit reviewed permission evidence per action.
    /// Source classification alone never grants permission.
    pub fn grant(&mut self, id: &str, action: Action, evidence: String) -> Result<(), Error> {
        let r = self.records.get_mut(id).ok_or(Error::Unknown)?;
        if r.withdrawn { return Err(Error::Denied); }
        if evidence.trim().is_empty() { return Err(Error::InvalidMetadata); }
        if let Some(s) = &r.source {
            if s.evidence.trim().is_empty() || s.jurisdiction.trim().is_empty() {
                return Err(Error::Denied);
            }
        }
        if self.rights_revision == u64::MAX { return Err(Error::Denied); }
        if r.grants.get(&action) != Some(&evidence) {
            // Reserve MAX for the fail-closed state. Never report a new grant
            // as successful when it would immediately deny every action.
            let next = self.rights_revision.checked_add(1).filter(|n| *n < u64::MAX).ok_or(Error::Denied)?;
            r.grants.insert(action, evidence);
            self.rights_revision = next;
        }
        Ok(())
    }

    pub fn revoke(&mut self, id: &str, action: Action) -> Result<(), Error> {
        if self.records.get_mut(id).ok_or(Error::Unknown)?.grants.remove(&action).is_some() {
            self.rights_revision = self.rights_revision.saturating_add(1);
        }
        Ok(())
    }

    /// Irreversible in this registry. Retain lineage for impact review.
    pub fn withdraw(&mut self, id: &str) -> Result<(), Error> {
        let r = self.records.get_mut(id).ok_or(Error::Unknown)?;
        if !r.withdrawn {
            r.withdrawn = true;
            r.grants.clear();
            self.rights_revision = self.rights_revision.saturating_add(1);
        }
        Ok(())
    }

    /// Every ancestor and the requested record must explicitly permit the action.
    /// Iterative traversal avoids recursion and repeated visits to shared ancestors.
    pub fn allowed(&self, id: &str, action: Action) -> bool {
        if self.rights_revision == u64::MAX { return false; }
        let mut pending = vec![id];
        let mut seen = BTreeSet::from([id]);
        while let Some(key) = pending.pop() {
            let Some(r) = self.records.get(key) else { return false; };
            if r.withdrawn || !r.grants.contains_key(&action) { return false; }
            for parent in &r.parents {
                if seen.insert(parent.as_str()) { pending.push(parent.as_str()); }
            }
        }
        true
    }

    /// Register lineage only after checking the relevant input permissions.
    /// No output permissions are inherited. Existing parents only, so no cycles.
    pub fn add_artifact(&mut self, id: String, kind: ArtifactKind, parents: BTreeSet<String>) -> Result<(), Error> {
        if id.trim().is_empty() { return Err(Error::InvalidMetadata); }
        if self.records.contains_key(&id) { return Err(Error::Duplicate); }
        if parents.is_empty() { return Err(Error::EmptyParents); }
        let action = match kind {
            ArtifactKind::Analysis => Action::Analyze,
            ArtifactKind::Extract | ArtifactKind::Dataset => Action::Extract,
            ArtifactKind::Model => Action::Train,
        };
        for parent in &parents {
            if !self.records.contains_key(parent) { return Err(Error::Unknown); }
            if !self.allowed(parent, action) { return Err(Error::Denied); }
        }
        self.records.insert(id, Record { source: None, artifact: Some(kind),
            parents, grants: BTreeMap::new(), withdrawn: false });
        Ok(())
    }

    pub fn source(&self, id: &str) -> Option<&Source> {
        self.records.get(id)?.source.as_ref()
    }

    pub fn artifact_kind(&self, id: &str) -> Option<ArtifactKind> {
        self.records.get(id)?.artifact
    }

    pub fn parents(&self, id: &str) -> Option<&BTreeSet<String>> {
        Some(&self.records.get(id)?.parents)
    }

    /// All descendants, including already withdrawn records, in stable ID order.
    pub fn affected(&self, id: &str) -> Result<BTreeSet<String>, Error> {
        if !self.records.contains_key(id) { return Err(Error::Unknown); }
        let mut found = BTreeSet::from([id.to_owned()]);
        // ponytail: scan to fixed point; index reverse edges only after profiling.
        loop {
            let before = found.len();
            for (key, record) in &self.records {
                if record.parents.iter().any(|p| found.contains(p)) {
                    found.insert(key.clone());
                }
            }
            if found.len() == before { break; }
        }
        found.remove(id);
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn source(kind: SourceKind) -> Source {
        Source { kind, origin: "synthetic origin".into(), edition: "v1".into(),
            jurisdiction: "synthetic jurisdiction".into(), evidence: "review record".into() }
    }
    fn parents(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }
    fn grant(r: &mut Registry, id: &str, action: Action) {
        r.grant(id, action, "synthetic approval".into()).unwrap();
    }

    #[test]
    fn all_categories_default_deny() {
        for kind in [SourceKind::Own, SourceKind::Licensed, SourceKind::PublicDomain, SourceKind::Other] {
            let mut r = Registry::new().unwrap();
            r.add_source("s".into(), source(kind)).unwrap();
            for action in [Action::Store, Action::Read, Action::Analyze, Action::Extract, Action::Train, Action::Export] {
                assert!(!r.allowed("s", action));
            }
        }
    }

    #[test]
    fn independent_actions_and_revocation() {
        let mut r = Registry::new().unwrap();
        r.add_source("s".into(), source(SourceKind::Own)).unwrap();
        grant(&mut r, "s", Action::Read);
        assert!(r.allowed("s", Action::Read));
        assert!(!r.allowed("s", Action::Train));
        grant(&mut r, "s", Action::Train);
        r.revoke("s", Action::Read).unwrap();
        assert!(!r.allowed("s", Action::Read));
        assert!(r.allowed("s", Action::Train));
    }

    #[test]
    fn missing_evidence_and_unknown_denied() {
        let mut r = Registry::new().unwrap();
        let mut s = source(SourceKind::Other);
        s.evidence.clear();
        r.add_source("s".into(), s).unwrap();
        assert_eq!(r.grant("s", Action::Train, "claim".into()), Err(Error::Denied));
        assert!(!r.allowed("missing", Action::Read));
        assert_eq!(r.grant("missing", Action::Read, "claim".into()), Err(Error::Unknown));
        assert_eq!(r.grant("s", Action::Read, " ".into()), Err(Error::InvalidMetadata));
    }

    #[test]
    fn lineage_requires_all_parents_and_no_implicit_grant() {
        let mut r = Registry::new().unwrap();
        for id in ["a", "b"] { r.add_source(id.into(), source(SourceKind::Licensed)).unwrap(); }
        grant(&mut r, "a", Action::Extract);
        assert_eq!(r.add_artifact("d".into(), ArtifactKind::Dataset, parents(&["a","b"])), Err(Error::Denied));
        grant(&mut r, "b", Action::Extract);
        r.add_artifact("d".into(), ArtifactKind::Dataset, parents(&["a","b"])).unwrap();
        assert!(!r.allowed("d", Action::Extract));
        grant(&mut r, "d", Action::Train);
        grant(&mut r, "a", Action::Train);
        assert!(!r.allowed("d", Action::Train));
        grant(&mut r, "b", Action::Train);
        assert!(r.allowed("d", Action::Train));
        r.revoke("b", Action::Train).unwrap();
        assert!(!r.allowed("d", Action::Train));
    }

    #[test]
    fn withdrawal_traces_model_and_blocks_future_use() {
        let mut r = Registry::new().unwrap();
        r.add_source("s".into(), source(SourceKind::Own)).unwrap();
        for action in [Action::Analyze, Action::Extract, Action::Train, Action::Export] { grant(&mut r, "s", action); }
        r.add_artifact("a".into(), ArtifactKind::Analysis, parents(&["s"])).unwrap();
        for action in [Action::Extract, Action::Train, Action::Export] { grant(&mut r, "a", action); }
        r.add_artifact("d".into(), ArtifactKind::Dataset, parents(&["a"])).unwrap();
        for action in [Action::Train, Action::Export] { grant(&mut r, "d", action); }
        r.add_artifact("m".into(), ArtifactKind::Model, parents(&["d"])).unwrap();
        grant(&mut r, "m", Action::Export);
        assert!(r.allowed("m", Action::Export));
        r.withdraw("s").unwrap();
        assert_eq!(r.affected("s").unwrap(), parents(&["a","d","m"]));
        assert!(!r.allowed("m", Action::Export));
        assert_eq!(r.grant("s", Action::Export, "again".into()), Err(Error::Denied));
        assert_eq!(r.parents("m"), Some(&parents(&["d"])));
    }

    #[test]
    fn invalid_lineage_and_duplicate_ids() {
        let mut r = Registry::new().unwrap();
        r.add_source("s".into(), source(SourceKind::Other)).unwrap();
        assert_eq!(r.add_source("s".into(), source(SourceKind::Own)), Err(Error::Duplicate));
        assert_eq!(r.add_artifact("d".into(), ArtifactKind::Extract, parents(&[])), Err(Error::EmptyParents));
        assert_eq!(r.add_artifact("d".into(), ArtifactKind::Extract, parents(&["d"])), Err(Error::Unknown));
        assert_eq!(r.source("s").unwrap().kind, SourceKind::Other);
        assert!(r.parents("d").is_none());
    }

    #[test]
    fn rights_revision_changes_only_for_mutations() {
        let mut r = Registry::new().unwrap();
        r.add_source("s".into(), source(SourceKind::Own)).unwrap();
        assert_eq!(r.rights_revision(), 0);
        grant(&mut r, "s", Action::Read);
        assert_eq!(r.rights_revision(), 1);
        grant(&mut r, "s", Action::Read);
        r.revoke("s", Action::Train).unwrap();
        assert_eq!(r.grant("s", Action::Read, " ".into()), Err(Error::InvalidMetadata));
        assert_eq!(r.rights_revision(), 1);
        r.grant("s", Action::Read, "new evidence".into()).unwrap();
        assert_eq!(r.rights_revision(), 2);
        r.revoke("s", Action::Read).unwrap();
        assert_eq!(r.rights_revision(), 3);
        r.withdraw("s").unwrap();
        r.withdraw("s").unwrap();
        assert_eq!(r.rights_revision(), 4);
    }

    #[test]
    fn saturated_revision_fails_closed() {
        let mut r = Registry::new().unwrap();
        r.add_source("s".into(), source(SourceKind::Own)).unwrap();
        grant(&mut r, "s", Action::Read);
        grant(&mut r, "s", Action::Train);
        r.rights_revision = u64::MAX - 1;
        assert!(r.allowed("s", Action::Train));
        assert_eq!(r.grant("s", Action::Export, "new".into()), Err(Error::Denied));
        assert_eq!(r.rights_revision(), u64::MAX - 1);
        assert!(!r.allowed("s", Action::Export));
        r.revoke("s", Action::Read).unwrap();
        assert_eq!(r.rights_revision(), u64::MAX);
        assert!(!r.allowed("s", Action::Read));
        assert!(!r.allowed("s", Action::Train));
        assert_eq!(r.grant("s", Action::Read, "again".into()), Err(Error::Denied));
        r.withdraw("s").unwrap();
        assert_eq!(r.rights_revision(), u64::MAX);
    }

    #[test]
    fn shared_ancestor_revocation_and_unrelated_source() {
        let mut r = Registry::new().unwrap();
        for id in ["root", "other"] {
            r.add_source(id.into(), source(SourceKind::Own)).unwrap();
            grant(&mut r, id, Action::Extract);
        }
        for id in ["left", "right"] {
            r.add_artifact(id.into(), ArtifactKind::Extract, parents(&["root"])).unwrap();
            grant(&mut r, id, Action::Extract);
        }
        r.add_artifact("joined".into(), ArtifactKind::Dataset, parents(&["left", "right"])).unwrap();
        grant(&mut r, "joined", Action::Extract);
        assert!(r.allowed("joined", Action::Extract));
        r.revoke("root", Action::Extract).unwrap();
        assert!(!r.allowed("joined", Action::Extract));
        assert!(r.allowed("other", Action::Extract));
        assert_eq!(r.affected("root").unwrap(), parents(&["left","right","joined"]));
        assert!(r.affected("other").unwrap().is_empty());
    }

    #[test]
    fn debug_omits_source_metadata_and_grant_evidence() {
        let mut r = Registry::new().unwrap();
        let mut s = source(SourceKind::Own);
        s.origin = "private-origin".into();
        s.edition = "private-edition".into();
        s.jurisdiction = "private-jurisdiction".into();
        s.evidence = "private-evidence".into();
        r.add_source("private-id".into(), s).unwrap();
        r.grant("private-id", Action::Read, "private-grant".into()).unwrap();
        let debug = format!("{r:?} {:?}", r.source("private-id").unwrap());
        for marker in ["private-origin", "private-edition", "private-jurisdiction", "private-evidence", "private-id", "private-grant"] {
            assert!(!debug.contains(marker));
        }
    }
}
