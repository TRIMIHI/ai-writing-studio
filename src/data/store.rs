//! The durable project store over a pluggable backend (W1 §4–§5).
//!
//! The backend is the durability seam: production code will use an on-disk backend,
//! tests use [`MemoryBackend`] and fault-injecting fakes. A commit either returns
//! `Ok` (durably acknowledged), `Failed` (known not committed) or `Unknown`.
//! The store only changes its own view after `Ok`.
use super::codec::{Reader, Writer};
use super::id::{BranchId, ChapterId, Id, IdAllocator, Kind, ProjectId, RevisionId, SnapshotId, SourceId};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Schema version recorded in every revision and in the project record.
pub const SCHEMA_VERSION: u32 = 1;

/// The project-level record: identity and the next ID serial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRecord {
    pub project: ProjectId,
    pub branch: BranchId,
    pub next_serial: u64,
    pub schema_version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterRecord {
    pub id: ChapterId,
    pub title: String,
    pub head: Option<RevisionId>,
}

/// An immutable committed revision of one chapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    id: RevisionId,
    chapter: ChapterId,
    branch: BranchId,
    parent: Option<RevisionId>,
    text: String,
    created_unix_ms: u64,
    schema_version: u32,
}

impl Revision {
    pub fn id(&self) -> RevisionId {
        self.id
    }
    pub fn chapter(&self) -> ChapterId {
        self.chapter
    }
    pub fn branch(&self) -> BranchId {
        self.branch
    }
    pub fn parent(&self) -> Option<RevisionId> {
        self.parent
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn created_unix_ms(&self) -> u64 {
        self.created_unix_ms
    }
    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }
}

/// An immutable record naming exact chapter revisions in order (W1 §4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    id: SnapshotId,
    entries: Vec<(ChapterId, RevisionId)>,
    created_unix_ms: u64,
}

impl Snapshot {
    pub fn id(&self) -> SnapshotId {
        self.id
    }
    pub fn entries(&self) -> &[(ChapterId, RevisionId)] {
        &self.entries
    }
    pub fn created_unix_ms(&self) -> u64 {
        self.created_unix_ms
    }
}

/// An imported external file: its content lives in `sources/<sha256 hex>` inside
/// the project folder; this record is the only visible reference to it (W1 §5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRecord {
    id: SourceId,
    name: String,
    sha256: [u8; 32],
    size: u64,
    created_unix_ms: u64,
}

impl SourceRecord {
    pub fn id(&self) -> SourceId {
        self.id
    }
    /// The file name the user imported, for display only.
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn sha256(&self) -> &[u8; 32] {
        &self.sha256
    }
    pub fn size(&self) -> u64 {
        self.size
    }
    pub fn created_unix_ms(&self) -> u64 {
        self.created_unix_ms
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.u8(RECORD_FORMAT);
        w.u64(self.id.serial());
        w.str(&self.name);
        w.bytes32(&self.sha256);
        w.u64(self.size);
        w.u64(self.created_unix_ms);
        w.finish()
    }

    pub(crate) fn decode(bytes: &[u8], project: ProjectId) -> Option<Self> {
        let mut r = Reader::new(bytes);
        start(&mut r)?;
        let record = SourceRecord {
            id: read_id(&mut r, project)?,
            name: r.str()?,
            sha256: r.bytes32()?,
            size: r.u64()?,
            created_unix_ms: r.u64()?,
        };
        done(&r, record)
    }
}

/// Record encoding for on-disk backends. Each record starts with format version 1;
/// IDs are stored as serials inside the project, which `decode` checks.
const RECORD_FORMAT: u8 = 1;

fn read_id<K: Kind>(r: &mut Reader<'_>, project: ProjectId) -> Option<Id<K>> {
    r.u64().map(|serial| Id::from_parts(project, serial))
}

fn read_opt_id<K: Kind>(r: &mut Reader<'_>, project: ProjectId) -> Option<Option<Id<K>>> {
    r.opt_u64().map(|o| o.map(|serial| Id::from_parts(project, serial)))
}

fn start(r: &mut Reader<'_>) -> Option<()> {
    (r.u8()? == RECORD_FORMAT).then_some(())
}

fn done<T>(r: &Reader<'_>, value: T) -> Option<T> {
    r.end().then_some(value)
}

impl ProjectRecord {
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.u8(RECORD_FORMAT);
        w.u128(self.project.to_u128());
        w.u64(self.branch.serial());
        w.u64(self.next_serial);
        w.u32(self.schema_version);
        w.finish()
    }

    pub(crate) fn decode(bytes: &[u8]) -> Option<Self> {
        let mut r = Reader::new(bytes);
        start(&mut r)?;
        let project = ProjectId::from_u128(r.u128()?);
        let branch = read_id(&mut r, project)?;
        let record = ProjectRecord { project, branch, next_serial: r.u64()?, schema_version: r.u32()? };
        done(&r, record)
    }
}

impl ChapterRecord {
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.u8(RECORD_FORMAT);
        w.u64(self.id.serial());
        w.str(&self.title);
        w.opt_u64(self.head.map(|h| h.serial()));
        w.finish()
    }

    pub(crate) fn decode(bytes: &[u8], project: ProjectId) -> Option<Self> {
        let mut r = Reader::new(bytes);
        start(&mut r)?;
        let record = ChapterRecord { id: read_id(&mut r, project)?, title: r.str()?, head: read_opt_id(&mut r, project)? };
        done(&r, record)
    }
}

impl Revision {
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.u8(RECORD_FORMAT);
        w.u64(self.id.serial());
        w.u64(self.chapter.serial());
        w.u64(self.branch.serial());
        w.opt_u64(self.parent.map(|p| p.serial()));
        w.str(&self.text);
        w.u64(self.created_unix_ms);
        w.u32(self.schema_version);
        w.finish()
    }

    pub(crate) fn decode(bytes: &[u8], project: ProjectId) -> Option<Self> {
        let mut r = Reader::new(bytes);
        start(&mut r)?;
        let revision = Revision {
            id: read_id(&mut r, project)?,
            chapter: read_id(&mut r, project)?,
            branch: read_id(&mut r, project)?,
            parent: read_opt_id(&mut r, project)?,
            text: r.str()?,
            created_unix_ms: r.u64()?,
            schema_version: r.u32()?,
        };
        done(&r, revision)
    }
}

impl Snapshot {
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.u8(RECORD_FORMAT);
        w.u64(self.id.serial());
        w.u64(self.entries.len() as u64);
        for (chapter, revision) in &self.entries {
            w.u64(chapter.serial());
            w.u64(revision.serial());
        }
        w.u64(self.created_unix_ms);
        w.finish()
    }

    pub(crate) fn decode(bytes: &[u8], project: ProjectId) -> Option<Self> {
        let mut r = Reader::new(bytes);
        start(&mut r)?;
        let id = read_id(&mut r, project)?;
        let count = r.u64()?;
        let mut entries = Vec::new();
        for _ in 0..count {
            entries.push((read_id(&mut r, project)?, read_id(&mut r, project)?));
        }
        let snapshot = Snapshot { id, entries, created_unix_ms: r.u64()? };
        done(&r, snapshot)
    }
}

/// One record change inside an atomic commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    PutProject(ProjectRecord),
    PutChapter(ChapterRecord),
    PutRevision(Revision),
    PutSnapshot(Snapshot),
    PutSource(SourceRecord),
}

/// Everything a backend holds for one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub project: ProjectRecord,
    pub chapters: BTreeMap<ChapterId, ChapterRecord>,
    pub revisions: BTreeMap<RevisionId, Revision>,
    pub snapshots: BTreeMap<SnapshotId, Snapshot>,
    pub sources: BTreeMap<SourceId, SourceRecord>,
}

impl Image {
    /// Apply a change set to a copy and return it; `None` if the set is invalid
    /// (no project record, or it would rewrite a committed revision).
    pub fn applied(base: Option<&Image>, changes: &[Change]) -> Option<Image> {
        let mut image = base.cloned();
        for change in changes {
            match change {
                Change::PutProject(record) => match &mut image {
                    Some(image) => image.project = record.clone(),
                    None => {
                        image = Some(Image {
                            project: record.clone(),
                            chapters: BTreeMap::new(),
                            revisions: BTreeMap::new(),
                            snapshots: BTreeMap::new(),
                            sources: BTreeMap::new(),
                        })
                    }
                },
                Change::PutChapter(record) => {
                    image.as_mut()?.chapters.insert(record.id, record.clone());
                }
                Change::PutRevision(revision) => {
                    let image = image.as_mut()?;
                    if image.revisions.get(&revision.id).is_some_and(|existing| existing != revision) {
                        return None;
                    }
                    image.revisions.insert(revision.id, revision.clone());
                }
                Change::PutSnapshot(snapshot) => {
                    let image = image.as_mut()?;
                    if image.snapshots.get(&snapshot.id).is_some_and(|existing| existing != snapshot) {
                        return None;
                    }
                    image.snapshots.insert(snapshot.id, snapshot.clone());
                }
                Change::PutSource(source) => {
                    let image = image.as_mut()?;
                    if image.sources.get(&source.id).is_some_and(|existing| existing != source) {
                        return None;
                    }
                    image.sources.insert(source.id, source.clone());
                }
            }
        }
        image
    }
}

impl Image {
    /// The whole image as one change set, for writing it to a fresh backend.
    pub(crate) fn as_changes(&self) -> Vec<Change> {
        let mut changes = vec![Change::PutProject(self.project.clone())];
        changes.extend(self.revisions.values().cloned().map(Change::PutRevision));
        changes.extend(self.chapters.values().cloned().map(Change::PutChapter));
        changes.extend(self.snapshots.values().cloned().map(Change::PutSnapshot));
        changes.extend(self.sources.values().cloned().map(Change::PutSource));
        changes
    }

    /// The same records under another project ID. Serials, texts and links stay;
    /// used when a restored copy must not share the original's identity.
    #[allow(dead_code)] // used by restore (W1 Task 10)
    pub(crate) fn reidentified(&self, to: ProjectId) -> Image {
        fn re<K: Kind>(id: Id<K>, to: ProjectId) -> Id<K> {
            Id::from_parts(to, id.serial())
        }
        let project = ProjectRecord { project: to, branch: re(self.project.branch, to), ..self.project.clone() };
        let chapters = self
            .chapters
            .values()
            .map(|c| ChapterRecord { id: re(c.id, to), title: c.title.clone(), head: c.head.map(|h| re(h, to)) })
            .map(|c| (c.id, c))
            .collect();
        let revisions = self
            .revisions
            .values()
            .map(|r| Revision {
                id: re(r.id, to),
                chapter: re(r.chapter, to),
                branch: re(r.branch, to),
                parent: r.parent.map(|p| re(p, to)),
                ..r.clone()
            })
            .map(|r| (r.id, r))
            .collect();
        let snapshots = self
            .snapshots
            .values()
            .map(|s| Snapshot {
                id: re(s.id, to),
                entries: s.entries.iter().map(|(c, r)| (re(*c, to), re(*r, to))).collect(),
                created_unix_ms: s.created_unix_ms,
            })
            .map(|s| (s.id, s))
            .collect();
        let sources = self.sources.values().map(|s| SourceRecord { id: re(s.id, to), ..s.clone() }).map(|s| (s.id, s)).collect();
        Image { project, chapters, revisions, snapshots, sources }
    }
}

/// Why a commit did not get a durable acknowledgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitError {
    /// Known not committed.
    Failed(Failure),
    /// May or may not be committed: reconcile before any retry (F04-04).
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Io,
    DiskFull,
    PermissionDenied,
    Invalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadError {
    Io,
    Corrupt,
}

/// The durability seam.
pub trait Backend {
    /// Read the durable state back, as after a reopen.
    fn load(&self) -> Result<Option<Image>, LoadError>;
    /// Apply all changes atomically. `Ok` means durably acknowledged.
    fn commit(&mut self, changes: &[Change]) -> Result<(), CommitError>;
    /// Take the one writer lock for this project; `false` if someone holds it.
    fn try_lock_writer(&mut self) -> bool;
    /// Release a lock this handle took.
    fn unlock_writer(&mut self);
}

/// An in-memory medium. Clones share the same medium, so dropping a store and
/// opening another on a clone behaves like close and reopen.
#[derive(Debug, Clone, Default)]
pub struct MemoryBackend {
    medium: Arc<Mutex<Medium>>,
}

#[derive(Debug, Default)]
struct Medium {
    image: Option<Image>,
    writer: bool,
}

impl MemoryBackend {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Medium> {
        self.medium.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Backend for MemoryBackend {
    fn load(&self) -> Result<Option<Image>, LoadError> {
        Ok(self.lock().image.clone())
    }

    fn commit(&mut self, changes: &[Change]) -> Result<(), CommitError> {
        let mut medium = self.lock();
        let next = Image::applied(medium.image.as_ref(), changes).ok_or(CommitError::Failed(Failure::Invalid))?;
        medium.image = Some(next);
        Ok(())
    }

    fn try_lock_writer(&mut self) -> bool {
        let mut medium = self.lock();
        !std::mem::replace(&mut medium.writer, true)
    }

    fn unlock_writer(&mut self) {
        self.lock().writer = false;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenError {
    NoProject,
    AlreadyExists,
    /// Another writer holds the project, so a new project cannot be created here.
    Locked,
    Load(LoadError),
    Commit(CommitError),
    IdSpaceExhausted,
    /// Written by an older version: back up, then migrate with explicit approval.
    NeedsMigration { found: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveError {
    UnknownChapter,
    EmptyTitle,
    IdSpaceExhausted,
    Commit(CommitError),
    /// An earlier commit has an unknown outcome; call `reconcile` first.
    NeedsReconcile,
    /// The base revision is not the chapter's current head.
    Conflict,
    /// This handle opened the project read-only.
    ReadOnly,
    EmptySnapshot,
    /// A chapter named in a snapshot has no saved revision yet.
    NoRevision,
    DuplicateChapter,
}

/// Whether this handle may write (W1 §5.4: one writer per project).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Write,
    ReadOnly,
}

/// Result of reading back after an unknown outcome (F04-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reconciled {
    NothingPending,
    /// The commit is durable; `revision` is the revision it created, if any.
    Committed { revision: Option<RevisionId> },
    /// The commit is not durable; one retry is safe.
    NotCommitted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReconcileError {
    Load(LoadError),
    /// The medium holds a different record under the same ID.
    Mismatch,
}

#[derive(Debug)]
struct Pending {
    changes: Vec<Change>,
    revision: Option<RevisionId>,
}

/// One open project.
#[derive(Debug)]
pub struct Store<B: Backend> {
    backend: B,
    image: Image,
    pending: Option<Pending>,
    access: Access,
}

impl<B: Backend> Drop for Store<B> {
    fn drop(&mut self) {
        if self.access == Access::Write {
            self.backend.unlock_writer();
        }
    }
}

impl<B: Backend> Store<B> {
    /// Create a new project on an empty medium.
    pub fn create(mut backend: B) -> Result<Self, OpenError> {
        if backend.load().map_err(OpenError::Load)?.is_some() {
            return Err(OpenError::AlreadyExists);
        }
        if !backend.try_lock_writer() {
            return Err(OpenError::Locked);
        }
        let project = ProjectId::generate();
        let mut ids = IdAllocator::new(project);
        let branch = ids.allocate().ok_or(OpenError::IdSpaceExhausted)?;
        let record = ProjectRecord { project, branch, next_serial: ids.next_serial(), schema_version: SCHEMA_VERSION };
        let changes = [Change::PutProject(record)];
        let image = Image::applied(None, &changes).ok_or(OpenError::Commit(CommitError::Failed(Failure::Invalid)));
        let committed = image.and_then(|image| backend.commit(&changes).map(|()| image).map_err(OpenError::Commit));
        match committed {
            Ok(image) => Ok(Self { backend, image, pending: None, access: Access::Write }),
            Err(e) => {
                backend.unlock_writer();
                Err(e)
            }
        }
    }

    /// Open an existing project: writable if the writer lock is free, otherwise read-only.
    pub fn open(mut backend: B) -> Result<Self, OpenError> {
        let image = backend.load().map_err(OpenError::Load)?.ok_or(OpenError::NoProject)?;
        let found = image.project.schema_version;
        if found < SCHEMA_VERSION {
            return Err(OpenError::NeedsMigration { found });
        }
        let newer = found > SCHEMA_VERSION;
        let access = if !newer && backend.try_lock_writer() { Access::Write } else { Access::ReadOnly };
        Ok(Self { backend, image, pending: None, access })
    }

    pub fn access(&self) -> Access {
        self.access
    }

    /// A fresh, consistent read of what the backend durably holds (for backups).
    pub(crate) fn durable_image(&self) -> Result<Option<Image>, LoadError> {
        self.backend.load()
    }

    /// True while an earlier commit has an unknown outcome (see `reconcile`).
    pub fn needs_reconcile(&self) -> bool {
        self.pending.is_some()
    }

    pub fn project_id(&self) -> ProjectId {
        self.image.project.project
    }

    pub fn branch_id(&self) -> BranchId {
        self.image.project.branch
    }

    pub fn chapter_exists(&self, chapter: ChapterId) -> bool {
        self.image.chapters.contains_key(&chapter)
    }

    pub fn head(&self, chapter: ChapterId) -> Option<RevisionId> {
        self.image.chapters.get(&chapter)?.head
    }

    pub fn revision(&self, id: RevisionId) -> Option<&Revision> {
        self.image.revisions.get(&id)
    }

    /// Chapters in this project with exactly this title.
    pub fn chapters_titled(&self, title: &str) -> Vec<ChapterId> {
        self.image.chapters.values().filter(|c| c.title == title).map(|c| c.id).collect()
    }

    pub fn add_chapter(&mut self, title: &str) -> Result<ChapterId, SaveError> {
        if title.trim().is_empty() {
            return Err(SaveError::EmptyTitle);
        }
        let mut ids = self.allocator();
        let id = ids.allocate().ok_or(SaveError::IdSpaceExhausted)?;
        let chapter = ChapterRecord { id, title: title.to_owned(), head: None };
        self.commit(vec![self.project_change(&ids), Change::PutChapter(chapter)], None)?;
        Ok(id)
    }

    pub fn save_revision(&mut self, chapter: ChapterId, base: Option<RevisionId>, text: &str) -> Result<RevisionId, SaveError> {
        let record = self.image.chapters.get(&chapter).ok_or(SaveError::UnknownChapter)?.clone();
        if record.head != base {
            return Err(SaveError::Conflict);
        }
        let mut ids = self.allocator();
        let id = ids.allocate().ok_or(SaveError::IdSpaceExhausted)?;
        let revision = Revision {
            id,
            chapter,
            branch: self.branch_id(),
            parent: base,
            text: text.to_owned(),
            created_unix_ms: now_unix_ms(),
            schema_version: SCHEMA_VERSION,
        };
        let head = ChapterRecord { head: Some(id), ..record };
        self.commit(vec![self.project_change(&ids), Change::PutRevision(revision), Change::PutChapter(head)], Some(id))?;
        Ok(id)
    }

    /// Record the current head revision of each chapter, in the given order.
    /// Record an imported file whose content is already published under
    /// `sources/<sha256 hex>`. Use `stage::import_source`, which publishes first.
    pub fn add_source(&mut self, name: &str, sha256: [u8; 32], size: u64) -> Result<SourceId, SaveError> {
        if name.trim().is_empty() {
            return Err(SaveError::EmptyTitle);
        }
        let mut ids = self.allocator();
        let id = ids.allocate().ok_or(SaveError::IdSpaceExhausted)?;
        let source = SourceRecord { id, name: name.to_owned(), sha256, size, created_unix_ms: now_unix_ms() };
        self.commit(vec![self.project_change(&ids), Change::PutSource(source)], None)?;
        Ok(id)
    }

    pub fn source(&self, id: SourceId) -> Option<&SourceRecord> {
        self.image.sources.get(&id)
    }

    /// Every imported file, in import order.
    pub fn sources(&self) -> impl Iterator<Item = &SourceRecord> {
        self.image.sources.values()
    }

    pub fn create_snapshot(&mut self, chapters: &[ChapterId]) -> Result<SnapshotId, SaveError> {
        if chapters.is_empty() {
            return Err(SaveError::EmptySnapshot);
        }
        let mut entries = Vec::with_capacity(chapters.len());
        for chapter in chapters {
            let record = self.image.chapters.get(chapter).ok_or(SaveError::UnknownChapter)?;
            if entries.iter().any(|(c, _)| c == chapter) {
                return Err(SaveError::DuplicateChapter);
            }
            entries.push((*chapter, record.head.ok_or(SaveError::NoRevision)?));
        }
        let mut ids = self.allocator();
        let id = ids.allocate().ok_or(SaveError::IdSpaceExhausted)?;
        let snapshot = Snapshot { id, entries, created_unix_ms: now_unix_ms() };
        self.commit(vec![self.project_change(&ids), Change::PutSnapshot(snapshot)], None)?;
        Ok(id)
    }

    pub fn snapshot(&self, id: SnapshotId) -> Option<&Snapshot> {
        self.image.snapshots.get(&id)
    }

    /// The exact texts a snapshot names, in its order; `None` if any revision is missing.
    pub fn snapshot_texts(&self, id: SnapshotId) -> Option<Vec<&str>> {
        self.snapshot(id)?.entries.iter().map(|(_, rev)| self.revision(*rev).map(Revision::text)).collect()
    }

    fn allocator(&self) -> IdAllocator {
        IdAllocator::resume(self.project_id(), self.image.project.next_serial)
    }

    fn project_change(&self, ids: &IdAllocator) -> Change {
        Change::PutProject(ProjectRecord { next_serial: ids.next_serial(), ..self.image.project.clone() })
    }

    /// Commit, and change the in-memory view only after a durable acknowledgement.
    /// An unknown outcome is remembered; no further commit runs until `reconcile`.
    fn commit(&mut self, changes: Vec<Change>, revision: Option<RevisionId>) -> Result<(), SaveError> {
        if self.access == Access::ReadOnly {
            return Err(SaveError::ReadOnly);
        }
        if self.pending.is_some() {
            return Err(SaveError::NeedsReconcile);
        }
        let next = Image::applied(Some(&self.image), &changes).ok_or(SaveError::Commit(CommitError::Failed(Failure::Invalid)))?;
        match self.backend.commit(&changes) {
            Ok(()) => {
                self.image = next;
                Ok(())
            }
            Err(CommitError::Unknown) => {
                self.pending = Some(Pending { changes, revision });
                Err(SaveError::Commit(CommitError::Unknown))
            }
            Err(e) => Err(SaveError::Commit(e)),
        }
    }

    /// Read the medium back and decide whether the pending commit is durable,
    /// comparing every record it wrote (IDs and full content), never retrying blindly.
    pub fn reconcile(&mut self) -> Result<Reconciled, ReconcileError> {
        let Some(pending) = self.pending.take() else {
            return Ok(Reconciled::NothingPending);
        };
        let loaded = match self.backend.load() {
            Ok(Some(image)) => image,
            Ok(None) => {
                self.pending = Some(pending);
                return Err(ReconcileError::Load(LoadError::Corrupt));
            }
            Err(e) => {
                self.pending = Some(pending);
                return Err(ReconcileError::Load(e));
            }
        };
        match Image::applied(Some(&loaded), &pending.changes) {
            Some(after) if after == loaded => {
                self.image = loaded;
                Ok(Reconciled::Committed { revision: pending.revision })
            }
            Some(_) => {
                self.image = loaded;
                Ok(Reconciled::NotCommitted)
            }
            None => {
                self.pending = Some(pending);
                Err(ReconcileError::Mismatch)
            }
        }
    }
}

fn now_unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLES: [&str; 3] = [
        "Chương một: Trời vừa hửng sáng, Lâm Phong bước ra khỏi động phủ.",
        "Chapter one: the morning fog lifted over the valley.",
        "第一章：晨雾散去，山谷里传来钟声。🙂",
    ];

    // W1-A01: create, save, close, reopen: same IDs and exact text.
    #[test]
    fn w1_a01_save_close_reopen_keeps_ids_text_and_revision() {
        let medium = MemoryBackend::new();
        let (project, branch, chapters, revisions) = {
            let mut store = Store::create(medium.clone()).unwrap();
            let mut chapters = Vec::new();
            let mut revisions = Vec::new();
            for (i, text) in SAMPLES.iter().enumerate() {
                let chapter = store.add_chapter(&format!("Chương {}", i + 1)).unwrap();
                let rev = store.save_revision(chapter, None, text).unwrap();
                chapters.push(chapter);
                revisions.push(rev);
            }
            (store.project_id(), store.branch_id(), chapters, revisions)
        }; // store dropped = closed
        let store = Store::open(medium).unwrap();
        assert_eq!(store.project_id(), project);
        assert_eq!(store.branch_id(), branch);
        for ((chapter, rev), text) in chapters.iter().zip(&revisions).zip(SAMPLES) {
            assert_eq!(store.head(*chapter), Some(*rev));
            let r = store.revision(*rev).unwrap();
            assert_eq!(r.text(), text);
            assert_eq!(r.chapter(), *chapter);
            assert_eq!(r.branch(), branch);
            assert_eq!(r.schema_version(), SCHEMA_VERSION);
        }
    }

    // W1-A01: a committed revision never changes; a new save makes a new revision.
    #[test]
    fn w1_a01_revision_is_immutable_after_commit() {
        let medium = MemoryBackend::new();
        let mut store = Store::create(medium.clone()).unwrap();
        let chapter = store.add_chapter("Mở đầu").unwrap();
        let first = store.save_revision(chapter, None, SAMPLES[0]).unwrap();
        let second = store.save_revision(chapter, Some(first), SAMPLES[1]).unwrap();
        assert_ne!(first, second);
        drop(store);
        let store = Store::open(medium).unwrap();
        assert_eq!(store.revision(first).unwrap().text(), SAMPLES[0]);
        assert_eq!(store.revision(second).unwrap().text(), SAMPLES[1]);
        assert_eq!(store.revision(second).unwrap().parent(), Some(first));
        assert_eq!(store.head(chapter), Some(second));
    }

    // W1-A01: the one MVP branch has a persistent ID that every revision records.
    #[test]
    fn w1_a01_default_branch_has_persistent_id() {
        let medium = MemoryBackend::new();
        let branch = Store::create(medium.clone()).unwrap().branch_id();
        let store = Store::open(medium).unwrap();
        assert_eq!(store.branch_id(), branch);
        assert_eq!(branch.project(), store.project_id());
    }

    // W1-A02: lookup by title stays inside one project.
    #[test]
    fn w1_a02_lookup_by_name_never_crosses_project() {
        let mut a = Store::create(MemoryBackend::new()).unwrap();
        let mut b = Store::create(MemoryBackend::new()).unwrap();
        let ca = a.add_chapter("Chương 1").unwrap();
        let cb = b.add_chapter("Chương 1").unwrap();
        assert_ne!(ca, cb);
        assert_eq!(a.chapters_titled("Chương 1"), vec![ca]);
        assert_eq!(b.chapters_titled("Chương 1"), vec![cb]);
        // An ID from another project is unknown here, never resolved.
        assert!(a.head(cb).is_none());
        assert_eq!(a.save_revision(cb, None, "x"), Err(SaveError::UnknownChapter));
    }

    #[test]
    fn w1_a01_open_empty_medium_is_refused() {
        assert_eq!(Store::open(MemoryBackend::new()).err(), Some(OpenError::NoProject));
    }

    #[test]
    fn w1_a01_empty_chapter_title_is_refused() {
        let mut store = Store::create(MemoryBackend::new()).unwrap();
        assert_eq!(store.add_chapter("  "), Err(SaveError::EmptyTitle));
    }
}

#[cfg(test)]
mod schema_tests {
    use super::*;

    fn medium_with_schema(version: u32) -> MemoryBackend {
        let mut medium = MemoryBackend::new();
        let project = ProjectId::generate();
        let mut ids = IdAllocator::new(project);
        let branch = ids.allocate().unwrap();
        let record = ProjectRecord { project, branch, next_serial: ids.next_serial(), schema_version: version };
        medium.commit(&[Change::PutProject(record)]).unwrap();
        medium
    }

    // W1-A12: a project written by a newer version is never written by this one.
    #[test]
    fn w1_a12_newer_schema_refused_for_write() {
        let medium = medium_with_schema(SCHEMA_VERSION + 1);
        let mut store = Store::open(medium.clone()).unwrap();
        assert_eq!(store.access(), Access::ReadOnly);
        assert_eq!(store.add_chapter("Chương 1"), Err(SaveError::ReadOnly));
        assert_eq!(medium.load().unwrap().unwrap().project.schema_version, SCHEMA_VERSION + 1);
        // It did not take the writer lock either.
        let mut other = medium.clone();
        assert!(other.try_lock_writer());
    }

    // W1-A12: an older schema is not opened until it is backed up and migrated with approval.
    #[test]
    fn w1_a12_older_schema_needs_backup_and_approval() {
        let medium = medium_with_schema(SCHEMA_VERSION - 1);
        assert_eq!(Store::open(medium.clone()).err(), Some(OpenError::NeedsMigration { found: SCHEMA_VERSION - 1 }));
        assert_eq!(medium.load().unwrap().unwrap().project.schema_version, SCHEMA_VERSION - 1);
    }
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;

    // W1-A14: a snapshot reads back the exact revisions it names, in order, after reopen.
    #[test]
    fn w1_a14_snapshot_reads_back_exact_revisions_after_reopen() {
        let medium = MemoryBackend::new();
        let mut store = Store::create(medium.clone()).unwrap();
        let one = store.add_chapter("Chương 1").unwrap();
        let two = store.add_chapter("Chương 2").unwrap();
        let r1 = store.save_revision(one, None, "một").unwrap();
        let r2 = store.save_revision(two, None, "hai").unwrap();
        let snap = store.create_snapshot(&[two, one]).unwrap();
        store.save_revision(one, Some(r1), "một (sửa sau)").unwrap();
        drop(store);
        let store = Store::open(medium).unwrap();
        let snapshot = store.snapshot(snap).unwrap();
        assert_eq!(snapshot.entries(), &[(two, r2), (one, r1)]);
        assert_eq!(store.snapshot_texts(snap).unwrap(), vec!["hai", "một"]);
    }

    // W1-A14: a stored snapshot record cannot be rewritten.
    #[test]
    fn w1_a14_snapshot_record_is_immutable() {
        let medium = MemoryBackend::new();
        let mut store = Store::create(medium.clone()).unwrap();
        let one = store.add_chapter("Chương 1").unwrap();
        let r1 = store.save_revision(one, None, "một").unwrap();
        let snap = store.create_snapshot(&[one]).unwrap();
        let mut forged = store.snapshot(snap).unwrap().clone();
        forged.entries.clear();
        let mut writer = medium.clone();
        assert_eq!(writer.commit(&[Change::PutSnapshot(forged)]), Err(CommitError::Failed(Failure::Invalid)));
        drop(store);
        let store = Store::open(medium).unwrap();
        assert_eq!(store.snapshot(snap).unwrap().entries(), &[(one, r1)]);
    }

    #[test]
    fn w1_a14_snapshot_needs_saved_known_distinct_chapters() {
        let mut store = Store::create(MemoryBackend::new()).unwrap();
        let one = store.add_chapter("Chương 1").unwrap();
        assert_eq!(store.create_snapshot(&[]), Err(SaveError::EmptySnapshot));
        assert_eq!(store.create_snapshot(&[one]), Err(SaveError::NoRevision));
        store.save_revision(one, None, "một").unwrap();
        assert_eq!(store.create_snapshot(&[one, one]), Err(SaveError::DuplicateChapter));
        let mut other = Store::create(MemoryBackend::new()).unwrap();
        let foreign = other.add_chapter("Chương 1").unwrap();
        assert_eq!(store.create_snapshot(&[foreign]), Err(SaveError::UnknownChapter));
    }
}

#[cfg(test)]
mod record_tests {
    use super::*;

    fn sample() -> (ProjectRecord, ChapterRecord, Revision, Snapshot) {
        let project = ProjectId::generate();
        let mut ids = IdAllocator::new(project);
        let branch = ids.allocate().unwrap();
        let chapter = ids.allocate().unwrap();
        let rev = ids.allocate().unwrap();
        let snap = ids.allocate().unwrap();
        let p = ProjectRecord { project, branch, next_serial: ids.next_serial(), schema_version: SCHEMA_VERSION };
        let c = ChapterRecord { id: chapter, title: "Chương 1 第一章".into(), head: Some(rev) };
        let r = Revision {
            id: rev,
            chapter,
            branch,
            parent: None,
            text: "Lâm Phong 🙂".into(),
            created_unix_ms: 1,
            schema_version: SCHEMA_VERSION,
        };
        let s = Snapshot { id: snap, entries: vec![(chapter, rev)], created_unix_ms: 2 };
        (p, c, r, s)
    }

    // W1-A01: records written to disk read back exactly, inside the same project.
    #[test]
    fn w1_a01_records_round_trip() {
        let (p, c, r, s) = sample();
        let pid = p.project;
        assert_eq!(ProjectRecord::decode(&p.encode()), Some(p));
        assert_eq!(ChapterRecord::decode(&c.encode(), pid), Some(c));
        assert_eq!(Revision::decode(&r.encode(), pid), Some(r));
        assert_eq!(Snapshot::decode(&s.encode(), pid), Some(s));
    }

    // W1-A11: a damaged or unknown-format record is refused, never half-read.
    #[test]
    fn w1_a11_damaged_records_are_refused() {
        let (p, _c, r, s) = sample();
        let pid = p.project;
        let bytes = r.encode();
        for cut in 0..bytes.len() {
            assert_eq!(Revision::decode(&bytes[..cut], pid), None);
        }
        let mut longer = bytes.clone();
        longer.push(0);
        assert_eq!(Revision::decode(&longer, pid), None);
        let mut other_format = bytes;
        other_format[0] = RECORD_FORMAT + 1;
        assert_eq!(Revision::decode(&other_format, pid), None);
        let mut snap = s.encode();
        snap[9] = 0xff; // entry count far beyond the bytes present
        assert_eq!(Snapshot::decode(&snap, pid), None);
        assert_eq!(ProjectRecord::decode(&p.encode()[..20]), None);
    }

    #[test]
    fn w1_a14_source_record_round_trips_and_rejects_trailing_bytes() {
        let project = ProjectId::generate();
        let mut ids = IdAllocator::new(project);
        let source =
            SourceRecord { id: ids.allocate().unwrap(), name: "Ghi chép.txt".into(), sha256: [7; 32], size: 42, created_unix_ms: 9 };
        let bytes = source.encode();
        assert_eq!(SourceRecord::decode(&bytes, project), Some(source));
        let mut longer = bytes;
        longer.push(0);
        assert_eq!(SourceRecord::decode(&longer, project), None);
    }
}
