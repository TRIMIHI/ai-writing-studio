//! The on-disk W1 backend: one redb database per project folder (W1 §3–§5.4).
//!
//! Folder layout (W1 §4.2): `project.db` is the authoritative redb database and
//! `project.lock` is the one-writer lock (std `File::try_lock`). The first opener
//! takes the lock and writes; later openers read only (redb `SingleWriter` mode).
//! Every commit is `Durability::Immediate` with two-phase commit, so `Ok` means
//! durable. A failed `commit()` is reported as an unknown outcome; the next load
//! reopens the database (redb repairs it) and reads back. Every open checks the
//! whole file's integrity, so a damaged file fails closed instead of being trusted.
use super::store::{Backend, Change, ChapterRecord, CommitError, Failure, Image, LoadError, ProjectRecord, Revision, Snapshot, SourceRecord};
use redb::{ConcurrencyMode, Database, ReadOnlyDatabase, ReadableDatabase, ReadableTable, TableDefinition};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

pub const DB_FILE: &str = "project.db";
pub const LOCK_FILE: &str = "project.lock";

const META: TableDefinition<&str, &[u8]> = TableDefinition::new("meta");
const CHAPTERS: TableDefinition<u64, &[u8]> = TableDefinition::new("chapters");
const REVISIONS: TableDefinition<u64, &[u8]> = TableDefinition::new("revisions");
const SNAPSHOTS: TableDefinition<u64, &[u8]> = TableDefinition::new("snapshots");
const SOURCES: TableDefinition<u64, &[u8]> = TableDefinition::new("sources");
const PROJECT_KEY: &str = "project";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskError {
    /// The folder already holds a project.
    AlreadyExists,
    /// No project database in the folder.
    NotFound,
    PermissionDenied,
    /// The database file is damaged or not a project database.
    Corrupt,
    Io,
}

enum Handle {
    Write(Database),
    Read(ReadOnlyDatabase),
}

pub struct DiskBackend {
    folder: PathBuf,
    handle: Option<Handle>,
    lock: Option<File>,
    /// A commit failed inside redb; reopen before the next read or write.
    needs_reopen: bool,
}

impl std::fmt::Debug for DiskBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiskBackend").field("folder", &self.folder).field("writer", &self.lock.is_some()).finish()
    }
}

fn builder() -> redb::Builder {
    let mut b = Database::builder();
    b.set_concurrency_mode(ConcurrencyMode::SingleWriter);
    b.set_check_integrity_on_open(true);
    b
}

fn io_error(e: &std::io::Error) -> DiskError {
    match e.kind() {
        std::io::ErrorKind::NotFound => DiskError::NotFound,
        std::io::ErrorKind::PermissionDenied => DiskError::PermissionDenied,
        _ => DiskError::Io,
    }
}

fn db_error(e: redb::DatabaseError) -> DiskError {
    match e {
        redb::DatabaseError::Storage(redb::StorageError::Io(io)) => io_error(&io),
        redb::DatabaseError::Storage(redb::StorageError::Corrupted(_)) => DiskError::Corrupt,
        redb::DatabaseError::UpgradeRequired(_) => DiskError::Corrupt,
        _ => DiskError::Io,
    }
}

fn failure(e: &redb::StorageError) -> Failure {
    match e {
        redb::StorageError::Io(io) => match io.kind() {
            std::io::ErrorKind::StorageFull => Failure::DiskFull,
            std::io::ErrorKind::PermissionDenied => Failure::PermissionDenied,
            _ => Failure::Io,
        },
        _ => Failure::Io,
    }
}

impl DiskBackend {
    /// Make a new, empty project database in `folder` (created if missing).
    /// Refuses a folder that already holds one.
    pub fn create(folder: &Path) -> Result<Self, DiskError> {
        std::fs::create_dir_all(folder).map_err(|e| io_error(&e))?;
        let db_path = folder.join(DB_FILE);
        let lock = Self::take_lock(folder)?.ok_or(DiskError::AlreadyExists)?;
        // create_new: never reuse or truncate an existing file.
        match OpenOptions::new().write(true).create_new(true).open(&db_path) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Err(DiskError::AlreadyExists),
            Err(e) => return Err(io_error(&e)),
        }
        let db = builder().create(&db_path).map_err(db_error)?;
        Ok(Self { folder: folder.to_owned(), handle: Some(Handle::Write(db)), lock: Some(lock), needs_reopen: false })
    }

    /// Open the project in `folder`: as the writer if nobody holds the lock,
    /// otherwise read-only.
    pub fn open(folder: &Path) -> Result<Self, DiskError> {
        let db_path = folder.join(DB_FILE);
        if !db_path.is_file() {
            return Err(DiskError::NotFound);
        }
        let lock = Self::take_lock(folder)?;
        let handle = if lock.is_some() {
            Handle::Write(builder().open(&db_path).map_err(db_error)?)
        } else {
            Handle::Read(builder().open_read_only(&db_path).map_err(db_error)?)
        };
        Ok(Self { folder: folder.to_owned(), handle: Some(handle), lock, needs_reopen: false })
    }

    /// Read the database in `folder` without taking or creating the lock file,
    /// so nothing is written there. Used to check backups.
    pub(crate) fn inspect(folder: &Path) -> Result<Option<Image>, DiskError> {
        let db_path = folder.join(DB_FILE);
        if !db_path.is_file() {
            return Err(DiskError::NotFound);
        }
        let backend = Self {
            folder: folder.to_owned(),
            handle: Some(Handle::Read(builder().open_read_only(&db_path).map_err(db_error)?)),
            lock: None,
            needs_reopen: false,
        };
        backend.load().map_err(|e| match e {
            LoadError::Corrupt => DiskError::Corrupt,
            LoadError::Io => DiskError::Io,
        })
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    fn take_lock(folder: &Path) -> Result<Option<File>, DiskError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(folder.join(LOCK_FILE))
            .map_err(|e| io_error(&e))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(e)) => Err(io_error(&e)),
        }
    }

    fn reopen(&mut self) -> Result<(), LoadError> {
        let db_path = self.folder.join(DB_FILE);
        let writer = matches!(self.handle, Some(Handle::Write(_)));
        self.handle = None; // close first: redb repairs on the next open
        let handle = if writer {
            Handle::Write(builder().open(&db_path).map_err(|_| LoadError::Io)?)
        } else {
            Handle::Read(builder().open_read_only(&db_path).map_err(|_| LoadError::Io)?)
        };
        self.handle = Some(handle);
        self.needs_reopen = false;
        Ok(())
    }

    fn read_image(txn: &redb::ReadTransaction) -> Result<Option<Image>, LoadError> {
        let meta = match txn.open_table(META) {
            Ok(table) => table,
            Err(redb::TableError::TableDoesNotExist(_)) => return Ok(None),
            Err(_) => return Err(LoadError::Io),
        };
        let Some(raw) = meta.get(PROJECT_KEY).map_err(|_| LoadError::Io)? else {
            return Ok(None);
        };
        let project = ProjectRecord::decode(raw.value()).ok_or(LoadError::Corrupt)?;
        let pid = project.project;
        let chapters = read_table(txn, CHAPTERS, |b| ChapterRecord::decode(b, pid), |c| c.id.serial())?;
        let revisions = read_table(txn, REVISIONS, |b| Revision::decode(b, pid), |r| r.id().serial())?;
        let snapshots = read_table(txn, SNAPSHOTS, |b| Snapshot::decode(b, pid), |s| s.id().serial())?;
        let sources = read_table(txn, SOURCES, |b| SourceRecord::decode(b, pid), |s| s.id().serial())?;
        Ok(Some(Image {
            project,
            chapters: chapters.into_iter().map(|c| (c.id, c)).collect(),
            revisions: revisions.into_iter().map(|r| (r.id(), r)).collect(),
            snapshots: snapshots.into_iter().map(|s| (s.id(), s)).collect(),
            sources: sources.into_iter().map(|s| (s.id(), s)).collect(),
        }))
    }
}

/// Read every record of one table; the key must equal the record's own serial.
fn read_table<T>(
    txn: &redb::ReadTransaction,
    def: TableDefinition<u64, &[u8]>,
    decode: impl Fn(&[u8]) -> Option<T>,
    serial: impl Fn(&T) -> u64,
) -> Result<Vec<T>, LoadError> {
    let table = match txn.open_table(def) {
        Ok(table) => table,
        Err(redb::TableError::TableDoesNotExist(_)) => return Ok(Vec::new()),
        Err(_) => return Err(LoadError::Io),
    };
    let mut out = Vec::new();
    for entry in table.iter().map_err(|_| LoadError::Io)? {
        let (key, value) = entry.map_err(|_| LoadError::Io)?;
        let record = decode(value.value()).ok_or(LoadError::Corrupt)?;
        if serial(&record) != key.value() {
            return Err(LoadError::Corrupt);
        }
        out.push(record);
    }
    Ok(out)
}

impl Backend for DiskBackend {
    fn load(&self) -> Result<Option<Image>, LoadError> {
        let txn = match &self.handle {
            Some(Handle::Write(db)) => db.begin_read(),
            Some(Handle::Read(db)) => db.begin_read(),
            None => return Err(LoadError::Io),
        }
        .map_err(|_| LoadError::Io)?;
        let image = Self::read_image(&txn)?;
        // Cross-check: every reference points at a record that exists.
        if let Some(image) = &image {
            let chapters_ok = image.chapters.values().all(|c| c.head.is_none_or(|h| image.revisions.contains_key(&h)));
            let revisions_ok = image.revisions.values().all(|r| image.chapters.contains_key(&r.chapter()));
            let snapshots_ok =
                image.snapshots.values().all(|s| s.entries().iter().all(|(_, rev)| image.revisions.contains_key(rev)));
            if !(chapters_ok && revisions_ok && snapshots_ok) {
                return Err(LoadError::Corrupt);
            }
        }
        Ok(image)
    }

    fn commit(&mut self, changes: &[Change]) -> Result<(), CommitError> {
        if self.needs_reopen {
            self.reopen().map_err(|_| CommitError::Failed(Failure::Io))?;
        }
        let Some(Handle::Write(db)) = &self.handle else {
            return Err(CommitError::Failed(Failure::PermissionDenied));
        };
        let fail = |e: &redb::StorageError| CommitError::Failed(failure(e));
        let mut txn = db.begin_write().map_err(|_| CommitError::Failed(Failure::Io))?;
        txn.set_durability(redb::Durability::Immediate).map_err(|_| CommitError::Failed(Failure::Io))?;
        txn.set_two_phase_commit(true);
        {
            let table_error = |e: redb::TableError| match e {
                redb::TableError::Storage(s) => fail(&s),
                _ => CommitError::Failed(Failure::Invalid),
            };
            let mut meta = txn.open_table(META).map_err(table_error)?;
            let mut chapters = txn.open_table(CHAPTERS).map_err(table_error)?;
            let mut revisions = txn.open_table(REVISIONS).map_err(table_error)?;
            let mut snapshots = txn.open_table(SNAPSHOTS).map_err(table_error)?;
            let mut sources = txn.open_table(SOURCES).map_err(table_error)?;
            for change in changes {
                let result = match change {
                    Change::PutProject(p) => meta.insert(PROJECT_KEY, p.encode().as_slice()).map(drop),
                    Change::PutChapter(c) => chapters.insert(c.id.serial(), c.encode().as_slice()).map(drop),
                    Change::PutRevision(r) => revisions.insert(r.id().serial(), r.encode().as_slice()).map(drop),
                    Change::PutSnapshot(s) => snapshots.insert(s.id().serial(), s.encode().as_slice()).map(drop),
                    Change::PutSource(s) => sources.insert(s.id().serial(), s.encode().as_slice()).map(drop),
                };
                result.map_err(|e| fail(&e))?;
            }
        }
        match txn.commit() {
            Ok(()) => Ok(()),
            Err(_) => {
                // May already be durable: the caller must reconcile (F04-04).
                self.needs_reopen = true;
                Err(CommitError::Unknown)
            }
        }
    }

    fn try_lock_writer(&mut self) -> bool {
        self.lock.is_some() && matches!(self.handle, Some(Handle::Write(_)))
    }

    fn unlock_writer(&mut self) {
        self.handle = None;
        self.lock = None;
    }
}

#[cfg(test)]
pub(crate) mod testdir {
    use std::path::{Path, PathBuf};

    /// A fresh folder under the system temp folder, removed on drop.
    pub(crate) struct TempDir(PathBuf);

    impl TempDir {
        pub(crate) fn new(label: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static N: AtomicU64 = AtomicU64::new(0);
            let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let name = format!("aws-w1-{label}-{}-{}-{nanos}", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
        pub(crate) fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testdir::TempDir;
    use super::*;
    use crate::data::store::{Access, OpenError, Store};

    const SAMPLES: [&str; 3] = [
        "Chương một: Trời vừa hửng sáng, Lâm Phong bước ra khỏi động phủ.",
        "Chapter one: the morning fog lifted over the valley.",
        "第一章：晨雾散去，山谷里传来钟声。🙂",
    ];

    // W1-A01 on the real disk: create, save, close, reopen keeps IDs, text and snapshot.
    #[test]
    fn w1_a01_disk_save_close_reopen_keeps_ids_and_text() {
        let dir = TempDir::new("reopen");
        let folder = dir.path().join("Truyện của tôi");
        let (project, branch, saved, snap) = {
            let mut store = Store::create(DiskBackend::create(&folder).unwrap()).unwrap();
            let mut saved = Vec::new();
            for (i, text) in SAMPLES.iter().enumerate() {
                let chapter = store.add_chapter(&format!("Chương {}", i + 1)).unwrap();
                let first = store.save_revision(chapter, None, "nháp").unwrap();
                let rev = store.save_revision(chapter, Some(first), text).unwrap();
                saved.push((chapter, first, rev));
            }
            let snap = store.create_snapshot(&[saved[2].0, saved[0].0]).unwrap();
            (store.project_id(), store.branch_id(), saved, snap)
        };
        let store = Store::open(DiskBackend::open(&folder).unwrap()).unwrap();
        assert_eq!(store.access(), Access::Write);
        assert_eq!(store.project_id(), project);
        assert_eq!(store.branch_id(), branch);
        for ((chapter, first, rev), text) in saved.iter().zip(SAMPLES) {
            assert_eq!(store.head(*chapter), Some(*rev));
            assert_eq!(store.revision(*rev).unwrap().text(), text);
            assert_eq!(store.revision(*rev).unwrap().parent(), Some(*first));
            assert_eq!(store.revision(*first).unwrap().text(), "nháp");
        }
        assert_eq!(store.chapters_titled("Chương 2"), vec![saved[1].0]);
        assert_eq!(store.snapshot_texts(snap).unwrap(), vec![SAMPLES[2], SAMPLES[0]]);
    }

    // W1-A07 on the real disk: a second opener is read-only and sees the writer's commits.
    #[test]
    fn w1_a07_disk_second_opener_is_read_only() {
        let dir = TempDir::new("lock");
        let mut writer = Store::create(DiskBackend::create(dir.path()).unwrap()).unwrap();
        let chapter = writer.add_chapter("Chương 1").unwrap();
        let reader = Store::open(DiskBackend::open(dir.path()).unwrap()).unwrap();
        assert_eq!(reader.access(), Access::ReadOnly);
        assert_eq!(reader.chapters_titled("Chương 1"), vec![chapter]);
        let rev = writer.save_revision(chapter, None, "của người ghi").unwrap();
        assert_eq!(writer.revision(rev).unwrap().text(), "của người ghi");
    }

    // W1-A07: closing the writer frees the project for the next writer.
    #[test]
    fn w1_a07_disk_lock_released_on_close() {
        let dir = TempDir::new("release");
        drop(Store::create(DiskBackend::create(dir.path()).unwrap()).unwrap());
        let again = Store::open(DiskBackend::open(dir.path()).unwrap()).unwrap();
        assert_eq!(again.access(), Access::Write);
    }

    // A folder that already holds a project is never overwritten by create.
    #[test]
    fn w1_a01_disk_create_refuses_existing_project() {
        let dir = TempDir::new("exists");
        drop(Store::create(DiskBackend::create(dir.path()).unwrap()).unwrap());
        assert_eq!(DiskBackend::create(dir.path()).err(), Some(DiskError::AlreadyExists));
        assert_eq!(DiskBackend::open(&dir.path().join("missing")).err(), Some(DiskError::NotFound));
        // An existing project opens with its data intact.
        assert!(Store::open(DiskBackend::open(dir.path()).unwrap()).is_ok());
    }

    // W1-A11: a damaged database file fails closed and is left as it was.
    #[test]
    fn w1_a11_disk_garbage_file_fails_closed() {
        let dir = TempDir::new("garbage");
        let db = dir.path().join(DB_FILE);
        let garbage = vec![0x5a_u8; 8192];
        std::fs::write(&db, &garbage).unwrap();
        let opened = DiskBackend::open(dir.path()).map(Store::open);
        assert!(!matches!(opened, Ok(Ok(_))), "garbage must not open as a project");
        if let Ok(Err(e)) = &opened {
            assert!(matches!(e, OpenError::Load(_) | OpenError::NoProject));
        }
        drop(opened);
        assert_eq!(std::fs::read(&db).unwrap(), garbage);
    }
}
