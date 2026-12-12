//! Staged publication of imported files (W1 §5, W1-A08).
//!
//! An import never writes outside the project folder and never touches the
//! user's original. The bytes go to `staging/<name>.part` (created new, never
//! overwritten), are hashed and verified, then move to `sources/<sha256 hex>`.
//! Only after that does one store commit add the visible reference. If the
//! commit fails, the published file is removed; if its outcome is unknown, the
//! file stays and `recover` decides on the next open.

use super::id::SourceId;
use super::sha256::{self, Sha256};
use super::store::{Access, Backend, CommitError, SaveError, SourceRecord, Store};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Folder for bytes being imported; only `w1-*.part` files here are W1's.
pub const STAGING_DIR: &str = "staging";
/// Folder of published imports, each named by the lower-case hex SHA-256 of its bytes.
pub const SOURCES_DIR: &str = "sources";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    /// The user's file could not be read; nothing was written.
    Read(io::ErrorKind),
    /// Writing inside the project folder failed; nothing became visible.
    Write(io::ErrorKind),
    /// The staging name already exists; it is left as it was.
    StagingCollision,
    /// The staged copy does not match what was read; it was removed.
    VerifyFailed,
    /// `sources/` already holds a different file under this name; left as it was.
    PublishConflict,
    /// The store did not record the import.
    Save(SaveError),
}

/// What `recover` removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Recovered {
    pub staging_removed: usize,
    pub orphans_removed: usize,
}

/// Where an imported file's bytes live.
pub fn source_path(folder: &Path, record: &SourceRecord) -> PathBuf {
    folder.join(SOURCES_DIR).join(sha256::to_hex(record.sha256()))
}

/// Copy `original` into the project and record it in one commit.
pub fn import_source<B: Backend>(folder: &Path, store: &mut Store<B>, original: &Path) -> Result<SourceId, ImportError> {
    import_with_stage_name(folder, store, original, &fresh_stage_name())
}

fn fresh_stage_name() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    format!("w1-{}-{nanos}-{}.part", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed))
}

pub(crate) fn import_with_stage_name<B: Backend>(
    folder: &Path,
    store: &mut Store<B>,
    original: &Path,
    stage_name: &str,
) -> Result<SourceId, ImportError> {
    if store.access() == Access::ReadOnly {
        return Err(ImportError::Save(SaveError::ReadOnly));
    }
    let name = original.file_name().map_or_else(|| "source".to_owned(), |n| n.to_string_lossy().into_owned());
    let staging = folder.join(STAGING_DIR);
    let sources = folder.join(SOURCES_DIR);
    let write_err = |e: io::Error| ImportError::Write(e.kind());
    fs::create_dir_all(&staging).map_err(write_err)?;
    fs::create_dir_all(&sources).map_err(write_err)?;

    // 1. Stage: read the original (read-only) into a file that must not exist yet.
    let mut input = File::open(original).map_err(|e| ImportError::Read(e.kind()))?;
    let staged = staging.join(stage_name);
    let mut out = match OpenOptions::new().write(true).create_new(true).open(&staged) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => return Err(ImportError::StagingCollision),
        Err(e) => return Err(write_err(e)),
    };
    let copied = copy_hashing(&mut input, &mut out).and_then(|r| out.sync_all().map(|()| r).map_err(|e| (false, e)));
    drop(out);
    let (digest, size) = match copied {
        Ok(r) => r,
        Err((read_side, e)) => {
            let _ = fs::remove_file(&staged);
            return Err(if read_side { ImportError::Read(e.kind()) } else { ImportError::Write(e.kind()) });
        }
    };

    // 2. Verify: the staged bytes must hash to what was read.
    if hash_file(&staged).ok() != Some((digest, size)) {
        let _ = fs::remove_file(&staged);
        return Err(ImportError::VerifyFailed);
    }

    // 3. Publish under the content name; identical bytes already there are reused.
    let target = sources.join(sha256::to_hex(&digest));
    let published_new = if target.exists() {
        let _ = fs::remove_file(&staged);
        if hash_file(&target).ok() != Some((digest, size)) {
            return Err(ImportError::PublishConflict);
        }
        false
    } else {
        if let Err(e) = fs::rename(&staged, &target) {
            let _ = fs::remove_file(&staged);
            return Err(write_err(e));
        }
        sync_dir(&sources);
        true
    };

    // 4. Commit the only visible reference.
    match store.add_source(&name, digest, size) {
        Ok(id) => Ok(id),
        Err(e) => {
            // An unknown outcome may already be durable: keep the bytes, `recover` decides.
            let unknown = matches!(e, SaveError::Commit(CommitError::Unknown));
            if published_new && !unknown {
                let _ = fs::remove_file(&target);
            }
            Err(ImportError::Save(e))
        }
    }
}

/// Stream `input` into `out`, hashing on the way. The error says which side failed.
pub(crate) fn copy_hashing(input: &mut File, out: &mut File) -> Result<([u8; 32], u64), (bool, io::Error)> {
    let mut hasher = Sha256::new();
    let mut size = 0u64;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = match input.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err((true, e)),
        };
        hasher.update(&buf[..n]);
        size += n as u64;
        out.write_all(&buf[..n]).map_err(|e| (false, e))?;
    }
    Ok((hasher.finish(), size))
}

pub(crate) fn hash_file(path: &Path) -> io::Result<([u8; 32], u64)> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut size = 0u64;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match file.read(&mut buf) {
            Ok(0) => return Ok((hasher.finish(), size)),
            Ok(n) => {
                hasher.update(&buf[..n]);
                size += n as u64;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// Make a rename durable where the platform allows syncing a folder.
pub(crate) fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(d) = File::open(dir) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

fn is_w1_stage_name(name: &str) -> bool {
    name.starts_with("w1-") && name.ends_with(".part")
}

fn is_content_name(name: &str) -> bool {
    name.len() == 64 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Clean up after interrupted imports. Call right after opening with write
/// access: removes `staging/w1-*.part` and `sources/<64 hex>` files that no
/// record names. Files with any other name are never touched, and a read-only
/// handle removes nothing.
pub fn recover<B: Backend>(folder: &Path, store: &Store<B>) -> io::Result<Recovered> {
    let mut report = Recovered::default();
    if store.access() == Access::ReadOnly {
        return Ok(report);
    }
    // While a commit outcome is unknown, an unreferenced file may still be named
    // by a record on disk: leave `sources/` alone until `reconcile`.
    let sources_settled = !store.needs_reconcile();
    for (dir, keep) in [(STAGING_DIR, None), (SOURCES_DIR, Some(()))] {
        let entries = match fs::read_dir(folder.join(dir)) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        for entry in entries {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let orphan = match keep {
                None => is_w1_stage_name(&name),
                Some(()) => sources_settled && is_content_name(&name) && !store.sources().any(|s| sha256::to_hex(s.sha256()) == name),
            };
            if orphan {
                fs::remove_file(entry.path())?;
                if keep.is_none() {
                    report.staging_removed += 1;
                } else {
                    report.orphans_removed += 1;
                }
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::disk::testdir::TempDir;
    use crate::data::disk::DiskBackend;
    use crate::data::fake::{Fault, FaultyBackend};
    use crate::data::sha256;
    use crate::data::store::{Access, CommitError, Failure, MemoryBackend, SaveError, Store};
    use std::fs;
    use std::path::Path;

    fn names(dir: &Path) -> Vec<String> {
        let mut out: Vec<String> = match fs::read_dir(dir) {
            Ok(entries) => entries.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect(),
            Err(_) => Vec::new(),
        };
        out.sort();
        out
    }

    fn original(dir: &TempDir, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.path().join("Ghi chép gốc.txt");
        fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn w1_a08_commit_failure_leaves_no_visible_reference() {
        let project = TempDir::new("stage-fail");
        let outside = TempDir::new("stage-fail-src");
        let file = original(&outside, b"tu tien gia");
        let medium = FaultyBackend::new();
        let mut store = Store::create(medium.clone()).unwrap();
        medium.inject(Fault::FailBefore(Failure::Io));

        let result = import_source(project.path(), &mut store, &file);

        assert_eq!(result, Err(ImportError::Save(SaveError::Commit(CommitError::Failed(Failure::Io)))));
        assert_eq!(store.sources().count(), 0);
        assert!(names(&project.path().join(SOURCES_DIR)).is_empty());
        assert!(names(&project.path().join(STAGING_DIR)).is_empty());
        drop(store);
        assert_eq!(Store::open(medium).unwrap().sources().count(), 0);
    }

    #[test]
    fn w1_a08_orphan_staging_recovered_on_open() {
        let project = TempDir::new("stage-recover");
        let outside = TempDir::new("stage-recover-src");
        let medium = MemoryBackend::new();
        let mut store = Store::create(medium.clone()).unwrap();
        let kept = import_source(project.path(), &mut store, &original(&outside, b"kept")).unwrap();
        let kept_path = source_path(project.path(), store.source(kept).unwrap());

        // Leftovers of an interrupted import, plus files W1 did not make.
        let staging = project.path().join(STAGING_DIR);
        let sources = project.path().join(SOURCES_DIR);
        fs::write(staging.join("w1-123-456-7.part"), b"half").unwrap();
        fs::write(sources.join(sha256::to_hex(&sha256::digest(b"orphan"))), b"orphan").unwrap();
        fs::write(staging.join("notes.txt"), b"user").unwrap();
        fs::write(sources.join("README.txt"), b"user").unwrap();

        // A read-only opener never deletes anything.
        let reader = Store::open(medium.clone()).unwrap();
        assert_eq!(reader.access(), Access::ReadOnly);
        assert_eq!(recover(project.path(), &reader).unwrap(), Recovered::default());
        assert_eq!(names(&staging).len(), 2);

        let report = recover(project.path(), &store).unwrap();

        assert_eq!(report, Recovered { staging_removed: 1, orphans_removed: 1 });
        assert_eq!(names(&staging), vec!["notes.txt".to_string()]);
        let mut expect = vec!["README.txt".to_string(), kept_path.file_name().unwrap().to_string_lossy().into_owned()];
        expect.sort();
        assert_eq!(names(&sources), expect);
        assert_eq!(fs::read(&kept_path).unwrap(), b"kept");
    }

    #[test]
    fn w1_a08_user_original_never_modified_or_removed() {
        let project = TempDir::new("stage-orig");
        let outside = TempDir::new("stage-orig-src");
        let bytes: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let file = original(&outside, &bytes);
        let before = fs::metadata(&file).unwrap().modified().unwrap();
        let medium = FaultyBackend::new();
        let mut store = Store::create(medium.clone()).unwrap();

        medium.inject(Fault::FailBefore(Failure::DiskFull));
        assert!(import_source(project.path(), &mut store, &file).is_err());
        let id = import_source(project.path(), &mut store, &file).unwrap();

        assert_eq!(fs::read(&file).unwrap(), bytes);
        assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), before);
        assert_eq!(names(outside.path()), vec!["Ghi chép gốc.txt".to_string()]);
        let record = store.source(id).unwrap();
        assert_eq!(record.name(), "Ghi chép gốc.txt");
        assert_eq!(record.size(), bytes.len() as u64);
        assert_eq!(record.sha256(), &sha256::digest(&bytes));
        assert_eq!(fs::read(source_path(project.path(), record)).unwrap(), bytes);
        assert!(names(&project.path().join(STAGING_DIR)).is_empty());
    }

    #[test]
    fn w1_a08_staging_collision_leaves_project_unchanged() {
        let project = TempDir::new("stage-collide");
        let outside = TempDir::new("stage-collide-src");
        let file = original(&outside, b"new bytes");
        let mut store = Store::create(MemoryBackend::new()).unwrap();
        let staging = project.path().join(STAGING_DIR);
        fs::create_dir_all(&staging).unwrap();
        fs::write(staging.join("w1-collide.part"), b"someone else's").unwrap();

        let result = import_with_stage_name(project.path(), &mut store, &file, "w1-collide.part");

        assert_eq!(result, Err(ImportError::StagingCollision));
        assert_eq!(fs::read(staging.join("w1-collide.part")).unwrap(), b"someone else's");
        assert_eq!(store.sources().count(), 0);
        assert!(names(&project.path().join(SOURCES_DIR)).is_empty());
    }

    #[test]
    fn w1_a08_import_survives_reopen_on_disk() {
        let project = TempDir::new("stage-disk");
        let outside = TempDir::new("stage-disk-src");
        let file = original(&outside, "Chương một".as_bytes());
        let id = {
            let mut store = Store::create(DiskBackend::create(project.path()).unwrap()).unwrap();
            import_source(project.path(), &mut store, &file).unwrap()
        };
        let store = Store::open(DiskBackend::open(project.path()).unwrap()).unwrap();
        let record = store.source(id).unwrap();
        assert_eq!(record.sha256(), &sha256::digest("Chương một".as_bytes()));
        assert_eq!(fs::read(source_path(project.path(), record)).unwrap(), "Chương một".as_bytes());
        assert_eq!(recover(project.path(), &store).unwrap(), Recovered::default());
    }

    #[test]
    fn w1_a08_same_content_shares_one_file() {
        let project = TempDir::new("stage-dedupe");
        let outside = TempDir::new("stage-dedupe-src");
        let file = original(&outside, b"same");
        let mut store = Store::create(MemoryBackend::new()).unwrap();
        let a = import_source(project.path(), &mut store, &file).unwrap();
        let b = import_source(project.path(), &mut store, &file).unwrap();
        assert_ne!(a, b);
        assert_eq!(names(&project.path().join(SOURCES_DIR)).len(), 1);
    }

    #[test]
    fn w1_a08_read_only_store_imports_nothing() {
        let project = TempDir::new("stage-ro");
        let outside = TempDir::new("stage-ro-src");
        let medium = MemoryBackend::new();
        let _writer = Store::create(medium.clone()).unwrap();
        let mut reader = Store::open(medium).unwrap();
        let result = import_source(project.path(), &mut reader, &original(&outside, b"x"));
        assert_eq!(result, Err(ImportError::Save(SaveError::ReadOnly)));
        assert!(!project.path().join(STAGING_DIR).exists());
        assert!(!project.path().join(SOURCES_DIR).exists());
    }
}
