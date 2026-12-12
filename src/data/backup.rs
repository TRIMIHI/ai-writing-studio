//! Manual backup with a manifest and checksums (W1 §6.1–6.2, W1-A10).
//!
//! A backup is built from one consistent read of the durable store (never a
//! live file copy) into `<destination>/<name>.partial/`. It holds a fresh
//! `project.db`, a copy of every imported file under `sources/`, and, written
//! last, `manifest.txt` listing each file's size and SHA-256. Only then is the
//! folder renamed to `<name>/` and checked again. A folder that still ends in
//! `.partial` or has no manifest is an interrupted backup: never verified.

use super::disk::{DB_FILE, DiskBackend, LOCK_FILE};
use super::id::ProjectId;
use super::sha256;
use super::stage::{SOURCES_DIR, copy_hashing, hash_file, source_path, sync_dir};
use super::store::{Backend, SCHEMA_VERSION, Store};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const MANIFEST_FILE: &str = "manifest.txt";
const MANIFEST_HEADER: &str = "ai-writing-studio backup 1";
const PARTIAL_SUFFIX: &str = ".partial";

/// What a check of a backup folder found (W6 §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupState {
    /// Every file matches the manifest and the database reads back.
    Verified,
    /// Interrupted or never checked: no complete manifest.
    Unverified,
    /// Checked and does not match: do not restore from it.
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupReport {
    pub path: PathBuf,
    pub state: BackupState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupError {
    /// An earlier save has an unknown outcome; reconcile before backing up.
    NeedsReconcile,
    /// Backups must live outside the project folder (W1 §6.1).
    DestinationInsideProject,
    /// The store could not be read consistently.
    Load,
    /// An imported file in the project no longer matches its record.
    SourceDamaged,
    /// Writing the backup failed; the unfinished folder was removed.
    Write(io::ErrorKind),
}

/// Where a test may stop a backup, to stand in for a crash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stop {
    AfterDatabase,
    AfterSources,
    BeforeRename,
}

/// Back up the project in `folder` into a new folder under `destination`.
pub fn backup<B: Backend>(folder: &Path, store: &Store<B>, destination: &Path) -> Result<BackupReport, BackupError> {
    backup_until(folder, store, destination, None)
}

pub(crate) fn backup_until<B: Backend>(
    folder: &Path,
    store: &Store<B>,
    destination: &Path,
    stop: Option<Stop>,
) -> Result<BackupReport, BackupError> {
    if store.needs_reconcile() {
        return Err(BackupError::NeedsReconcile);
    }
    if is_inside(destination, folder) {
        return Err(BackupError::DestinationInsideProject);
    }
    let image = store.durable_image().ok().flatten().ok_or(BackupError::Load)?;
    let write_err = |e: io::Error| BackupError::Write(e.kind());
    fs::create_dir_all(destination).map_err(write_err)?;
    let (name, partial) = new_partial(destination, image.project.project).map_err(write_err)?;
    let unverified = |path: &Path| Ok(BackupReport { path: path.to_owned(), state: BackupState::Unverified });

    let result = (|| {
        // 1. A fresh database from one consistent read.
        {
            let mut db = DiskBackend::create(&partial).map_err(|_| BackupError::Write(io::ErrorKind::Other))?;
            db.commit(&image.as_changes()).map_err(|_| BackupError::Write(io::ErrorKind::Other))?;
        }
        fs::remove_file(partial.join(LOCK_FILE)).map_err(write_err)?;
        if stop == Some(Stop::AfterDatabase) {
            return unverified(&partial);
        }
        // 2. Every imported file, checked against its record while copying.
        let sources = partial.join(SOURCES_DIR);
        fs::create_dir(&sources).map_err(write_err)?;
        for record in image.sources.values() {
            let hex = sha256::to_hex(record.sha256());
            let mut input = File::open(source_path(folder, record)).map_err(|_| BackupError::SourceDamaged)?;
            let mut out = OpenOptions::new().write(true).create_new(true).open(sources.join(&hex)).map_err(write_err)?;
            let copied = copy_hashing(&mut input, &mut out).map_err(|(read_side, e)| {
                if read_side { BackupError::SourceDamaged } else { BackupError::Write(e.kind()) }
            })?;
            if copied != (*record.sha256(), record.size()) {
                return Err(BackupError::SourceDamaged);
            }
            out.sync_all().map_err(write_err)?;
        }
        sync_dir(&sources);
        if stop == Some(Stop::AfterSources) {
            return unverified(&partial);
        }
        // 3. The manifest, last.
        let mut body = format!(
            "{MANIFEST_HEADER}\nproject {}\nschema {}\ncreated {}\n",
            image.project.project,
            image.project.schema_version,
            now_unix_ms()
        );
        let mut files = vec![DB_FILE.to_owned()];
        files.extend(image.sources.values().map(|r| format!("{SOURCES_DIR}/{}", sha256::to_hex(r.sha256()))));
        files.dedup();
        for file in &files {
            let (digest, size) = hash_file(&partial.join(file)).map_err(write_err)?;
            body.push_str(&format!("file {file} {size} {}\n", sha256::to_hex(&digest)));
        }
        let end = sha256::to_hex(&sha256::digest(body.as_bytes()));
        body.push_str(&format!("end {end}\n"));
        let mut manifest = OpenOptions::new().write(true).create_new(true).open(partial.join(MANIFEST_FILE)).map_err(write_err)?;
        manifest.write_all(body.as_bytes()).and_then(|()| manifest.sync_all()).map_err(write_err)?;
        sync_dir(&partial);
        if stop == Some(Stop::BeforeRename) {
            return unverified(&partial);
        }
        // 4. Only a complete backup gets its final name; then check it again.
        let done = destination.join(&name);
        fs::rename(&partial, &done).map_err(write_err)?;
        sync_dir(destination);
        let state = verify_backup(&done);
        Ok(BackupReport { path: done, state })
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&partial);
    }
    result
}

fn new_partial(destination: &Path, project: ProjectId) -> io::Result<(String, PathBuf)> {
    let hex = project.to_string();
    let base = format!("aws-backup-{}-{}", &hex[2..10], now_unix_ms());
    for n in 0..100u32 {
        let name = if n == 0 { base.clone() } else { format!("{base}-{n}") };
        if destination.join(&name).exists() {
            continue;
        }
        let partial = destination.join(format!("{name}{PARTIAL_SUFFIX}"));
        match fs::create_dir(&partial) {
            Ok(()) => return Ok((name, partial)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::from(io::ErrorKind::AlreadyExists))
}

/// True if `inner` is `outer` or lies under it. Works for paths that do not exist yet.
fn is_inside(inner: &Path, outer: &Path) -> bool {
    let Ok(outer) = fs::canonicalize(outer) else { return false };
    let mut existing = inner.to_path_buf();
    let mut rest = Vec::new();
    while !existing.exists() {
        match (existing.file_name().map(|n| n.to_owned()), existing.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                existing = parent.to_path_buf();
            }
            _ => return false,
        }
    }
    let Ok(mut full) = fs::canonicalize(&existing) else { return false };
    for name in rest.into_iter().rev() {
        full.push(name);
    }
    full.starts_with(&outer)
}

/// The parts of a manifest that restore needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Manifest {
    pub(crate) project: ProjectId,
    /// Relative path (with `/`) to (size, sha256 hex).
    pub(crate) files: BTreeMap<String, (u64, String)>,
}

fn allowed_file(path: &str) -> bool {
    path == DB_FILE
        || path.strip_prefix(SOURCES_DIR).and_then(|p| p.strip_prefix('/')).is_some_and(|hex| {
            hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
}

pub(crate) fn parse_manifest(text: &str) -> Option<Manifest> {
    let body_end = text.rfind("end ")?;
    let (body, end_line) = text.split_at(body_end);
    let end = end_line.strip_prefix("end ")?.strip_suffix('\n')?;
    if sha256::to_hex(&sha256::digest(body.as_bytes())) != end {
        return None;
    }
    let mut lines = body.lines();
    if lines.next()? != MANIFEST_HEADER {
        return None;
    }
    let project = ProjectId::parse(lines.next()?.strip_prefix("project ")?)?;
    let schema: u32 = lines.next()?.strip_prefix("schema ")?.parse().ok()?;
    if schema != SCHEMA_VERSION {
        return None;
    }
    lines.next()?.strip_prefix("created ")?.parse::<u64>().ok()?;
    let mut files = BTreeMap::new();
    for line in lines {
        let mut parts = line.strip_prefix("file ")?.split(' ');
        let (path, size, hex) = (parts.next()?, parts.next()?.parse::<u64>().ok()?, parts.next()?);
        if parts.next().is_some() || !allowed_file(path) || hex.len() != 64 {
            return None;
        }
        if files.insert(path.to_owned(), (size, hex.to_owned())).is_some() {
            return None;
        }
    }
    files.contains_key(DB_FILE).then_some(Manifest { project, files })
}

/// Check a backup folder against its manifest and read its database back.
pub fn verify_backup(path: &Path) -> BackupState {
    if path.to_string_lossy().ends_with(PARTIAL_SUFFIX) {
        return BackupState::Unverified;
    }
    let text = match fs::read_to_string(path.join(MANIFEST_FILE)) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return BackupState::Unverified,
        Err(_) => return BackupState::Failed,
    };
    match check(path, &text) {
        Some(()) => BackupState::Verified,
        None => BackupState::Failed,
    }
}

fn check(path: &Path, text: &str) -> Option<()> {
    let manifest = parse_manifest(text)?;
    for (file, (size, hex)) in &manifest.files {
        let (digest, actual) = hash_file(&path.join(file)).ok()?;
        if actual != *size || sha256::to_hex(&digest) != *hex {
            return None;
        }
    }
    // Nothing unlisted may sit beside the listed files.
    for entry in fs::read_dir(path).ok()? {
        let name = entry.ok()?.file_name().to_string_lossy().into_owned();
        if !(name == MANIFEST_FILE || name == SOURCES_DIR || manifest.files.contains_key(&name)) {
            return None;
        }
    }
    if let Ok(entries) = fs::read_dir(path.join(SOURCES_DIR)) {
        for entry in entries {
            let name = entry.ok()?.file_name().to_string_lossy().into_owned();
            if !manifest.files.contains_key(&format!("{SOURCES_DIR}/{name}")) {
                return None;
            }
        }
    }
    let image = DiskBackend::inspect(path).ok()??;
    let sources_listed = image
        .sources
        .values()
        .all(|r| manifest.files.contains_key(&format!("{SOURCES_DIR}/{}", sha256::to_hex(r.sha256()))));
    (image.project.project == manifest.project && sources_listed).then_some(())
}

fn now_unix_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

#[cfg(test)]
pub(crate) mod fixture {
    use crate::data::disk::DiskBackend;
    use crate::data::disk::testdir::TempDir;
    use crate::data::stage::import_source;
    use crate::data::store::Store;

    /// A project on disk with a chapter, two revisions, a snapshot and an import.
    pub(crate) fn project() -> (TempDir, Store<DiskBackend>) {
        let dir = TempDir::new("backup-project");
        let outside = TempDir::new("backup-original");
        let mut store = Store::create(DiskBackend::create(dir.path()).unwrap()).unwrap();
        let chapter = store.add_chapter("Chương 1").unwrap();
        let first = store.save_revision(chapter, None, "Ngày xưa").unwrap();
        store.save_revision(chapter, Some(first), "Ngày xưa, có một người").unwrap();
        store.create_snapshot(&[chapter]).unwrap();
        let original = outside.path().join("ghi-chep.txt");
        std::fs::write(&original, "tư liệu").unwrap();
        import_source(dir.path(), &mut store, &original).unwrap();
        (dir, store)
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::project;
    use super::*;
    use crate::data::disk::testdir::TempDir;
    use crate::data::fake::{Fault, FaultyBackend};
    use crate::data::store::{SaveError, Store};
    use std::fs;

    #[test]
    fn w1_a10_completed_backup_verifies_against_manifest() {
        let (project_dir, store) = project();
        let dest = TempDir::new("backup-dest");

        let report = backup(project_dir.path(), &store, dest.path()).unwrap();

        assert_eq!(report.state, BackupState::Verified);
        assert!(report.path.starts_with(dest.path()));
        assert_eq!(verify_backup(&report.path), BackupState::Verified);
        let manifest = fs::read_to_string(report.path.join(MANIFEST_FILE)).unwrap();
        assert!(manifest.starts_with("ai-writing-studio backup 1\n"));
        assert!(manifest.contains(&format!("project {}\n", store.project_id())));
        assert!(manifest.contains("file project.db "));
        assert_eq!(manifest.matches("file sources/").count(), 1);
        assert!(!report.path.join("project.lock").exists());
    }

    #[test]
    fn w1_a10_interrupted_backup_is_not_verified() {
        let (project_dir, store) = project();
        for stop in [Stop::AfterDatabase, Stop::AfterSources, Stop::BeforeRename] {
            let dest = TempDir::new("backup-interrupt");
            let result = backup_until(project_dir.path(), &store, dest.path(), Some(stop));
            assert_eq!(result.as_ref().map(|r| r.state), Ok(BackupState::Unverified), "{stop:?}");
            let left = result.unwrap().path;
            assert!(left.to_string_lossy().ends_with(".partial"), "{stop:?}");
            assert_eq!(verify_backup(&left), BackupState::Unverified, "{stop:?}");
        }
        // A finished backup whose manifest is gone is not verified either.
        let dest = TempDir::new("backup-no-manifest");
        let done = backup(project_dir.path(), &store, dest.path()).unwrap();
        fs::remove_file(done.path.join(MANIFEST_FILE)).unwrap();
        assert_eq!(verify_backup(&done.path), BackupState::Unverified);
    }

    #[test]
    fn w1_a10_changed_or_extra_file_fails_verification() {
        let (project_dir, store) = project();
        let dest = TempDir::new("backup-tamper");
        let done = backup(project_dir.path(), &store, dest.path()).unwrap();
        let source = fs::read_dir(done.path.join("sources")).unwrap().next().unwrap().unwrap().path();

        fs::write(&source, "đã sửa").unwrap();
        assert_eq!(verify_backup(&done.path), BackupState::Failed);

        fs::write(&source, "tư liệu").unwrap();
        assert_eq!(verify_backup(&done.path), BackupState::Verified);
        fs::write(done.path.join("sources").join("extra.txt"), "x").unwrap();
        assert_eq!(verify_backup(&done.path), BackupState::Failed);
    }

    #[test]
    fn w1_a10_backup_refuses_destination_inside_project() {
        let (project_dir, store) = project();
        let inside = project_dir.path().join("backups");
        assert_eq!(backup(project_dir.path(), &store, &inside).map(|r| r.state), Err(BackupError::DestinationInsideProject));
    }

    #[test]
    fn w1_a10_backup_waits_for_reconcile() {
        let project_dir = TempDir::new("backup-pending");
        let dest = TempDir::new("backup-pending-dest");
        let medium = FaultyBackend::new();
        let mut store = Store::create(medium.clone()).unwrap();
        medium.inject(Fault::UnknownApplied);
        assert_eq!(store.add_chapter("Chương 1"), Err(SaveError::Commit(crate::data::store::CommitError::Unknown)));
        assert_eq!(backup(project_dir.path(), &store, dest.path()).map(|r| r.state), Err(BackupError::NeedsReconcile));
        assert_eq!(fs::read_dir(dest.path()).unwrap().count(), 0);
    }
}
