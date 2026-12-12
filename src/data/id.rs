//! Persistent, project-qualified identifiers (W1 §4.1, AA03, PCR01-08).
//!
//! A project ID is 128 bits drawn from the standard library's per-process random
//! hash keys mixed with the clock, the process ID and a counter (no external crate).
//! Every other ID is the project ID plus a per-project serial number, so the same
//! title in two projects can never share an ID. Text form:
//! project `p-<32 hex>`, others `<32 hex>/<kind>/<serial>`.
use std::fmt;
use std::hash::{BuildHasher, Hasher};
use std::marker::PhantomData;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProjectId(u128);

impl ProjectId {
    /// A new, practically unique project ID.
    pub fn generate() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let half = |salt: u64| {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u64(salt);
            h.write_u64(n);
            h.write_u128(nanos);
            h.write_u32(std::process::id());
            h.finish()
        };
        Self((u128::from(half(1)) << 64) | u128::from(half(2)))
    }

    pub fn parse(text: &str) -> Option<Self> {
        parse_hex128(text.strip_prefix("p-")?).map(Self)
    }

    pub(crate) fn to_u128(self) -> u128 {
        self.0
    }

    pub(crate) fn from_u128(raw: u128) -> Self {
        Self(raw)
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "p-{:032x}", self.0)
    }
}

impl fmt::Debug for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

fn parse_hex128(hex: &str) -> Option<u128> {
    if hex.len() != 32 || !hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    u128::from_str_radix(hex, 16).ok()
}

/// The kind of a durable entity. Sealed: only the kinds below exist.
pub trait Kind: sealed::Sealed + Copy {
    const NAME: &'static str;
}
mod sealed {
    pub trait Sealed {}
}
macro_rules! kinds {
    ($($kind:ident $alias:ident $name:literal),* $(,)?) => {$(
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
        pub struct $kind;
        impl sealed::Sealed for $kind {}
        impl Kind for $kind { const NAME: &'static str = $name; }
        pub type $alias = Id<$kind>;
    )*};
}
kinds! {
    BranchKind BranchId "branch",
    ChapterKind ChapterId "chapter",
    RevisionKind RevisionId "revision",
    SourceKind SourceId "source",
    EntityKind EntityId "entity",
    SnapshotKind SnapshotId "snapshot",
}

/// A durable ID of kind `K`, qualified by its project.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id<K: Kind> {
    project: ProjectId,
    serial: u64,
    kind: PhantomData<K>,
}

impl<K: Kind> Id<K> {
    pub fn project(&self) -> ProjectId {
        self.project
    }

    pub fn serial(&self) -> u64 {
        self.serial
    }

    /// Rebuild a stored ID inside its project.
    pub(crate) fn from_parts(project: ProjectId, serial: u64) -> Self {
        Self { project, serial, kind: PhantomData }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('/');
        let project = ProjectId(parse_hex128(parts.next()?)?);
        if parts.next()? != K::NAME {
            return None;
        }
        let serial = parts.next()?;
        if parts.next().is_some() || serial.is_empty() || !serial.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if serial.len() > 1 && serial.starts_with('0') {
            return None;
        }
        Some(Self { project, serial: serial.parse().ok()?, kind: PhantomData })
    }
}

impl<K: Kind> fmt::Display for Id<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:032x}/{}/{}", self.project.0, K::NAME, self.serial)
    }
}

impl<K: Kind> fmt::Debug for Id<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Hands out IDs inside one project. The store persists `next_serial` so IDs never repeat.
#[derive(Debug, Clone)]
pub struct IdAllocator {
    project: ProjectId,
    next: u64,
}

impl IdAllocator {
    pub fn new(project: ProjectId) -> Self {
        Self { project, next: 1 }
    }

    pub fn resume(project: ProjectId, next_serial: u64) -> Self {
        Self { project, next: next_serial }
    }

    pub fn project(&self) -> ProjectId {
        self.project
    }

    pub fn next_serial(&self) -> u64 {
        self.next
    }

    /// The next ID, or `None` once the serial space is used up (state unchanged).
    pub fn allocate<K: Kind>(&mut self) -> Option<Id<K>> {
        let serial = self.next;
        self.next = serial.checked_add(1)?;
        Some(Id { project: self.project, serial, kind: PhantomData })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    // W1-A01 / AA03: persistent IDs are their own types, never Core's process-local IDs.
    #[test]
    fn w1_a01_ids_are_not_core_scope() {
        use std::any::TypeId;
        assert_ne!(TypeId::of::<ChapterId>(), TypeId::of::<crate::writing::ChapterId>());
    }

    // W1-A01: an ID written out as text reads back as the same ID (it can be stored).
    #[test]
    fn w1_a01_ids_round_trip_through_text() {
        let project = ProjectId::generate();
        let mut ids = IdAllocator::new(project);
        let chapter: ChapterId = ids.allocate().unwrap();
        let revision: RevisionId = ids.allocate().unwrap();
        assert_eq!(ProjectId::parse(&project.to_string()), Some(project));
        assert_eq!(ChapterId::parse(&chapter.to_string()), Some(chapter));
        assert_eq!(RevisionId::parse(&revision.to_string()), Some(revision));
    }

    // A chapter ID's text cannot be read back as another kind of ID.
    #[test]
    fn w1_a01_id_text_keeps_its_kind() {
        let mut ids = IdAllocator::new(ProjectId::generate());
        let chapter: ChapterId = ids.allocate().unwrap();
        assert_eq!(RevisionId::parse(&chapter.to_string()), None);
        assert_eq!(ChapterId::parse("not an id"), None);
        assert_eq!(ChapterId::parse(""), None);
    }

    // W1-A02 / PCR01-08: the same first chapter in two projects gets two different IDs.
    #[test]
    fn w1_a02_same_name_in_two_projects_gives_different_ids() {
        let mut a = IdAllocator::new(ProjectId::generate());
        let mut b = IdAllocator::new(ProjectId::generate());
        let ca: ChapterId = a.allocate().unwrap();
        let cb: ChapterId = b.allocate().unwrap();
        assert_ne!(ca, cb);
        assert_ne!(ca.project(), cb.project());
    }

    #[test]
    fn w1_a02_generated_project_ids_are_distinct() {
        let ids: HashSet<ProjectId> = (0..2000).map(|_| ProjectId::generate()).collect();
        assert_eq!(ids.len(), 2000);
    }

    // IDs inside one project never repeat, and the allocator can resume from a stored counter.
    #[test]
    fn w1_a01_allocator_never_repeats_and_resumes() {
        let project = ProjectId::generate();
        let mut ids = IdAllocator::new(project);
        let first: ChapterId = ids.allocate().unwrap();
        let second: ChapterId = ids.allocate().unwrap();
        assert_ne!(first, second);
        let mut resumed = IdAllocator::resume(project, ids.next_serial());
        let third: ChapterId = resumed.allocate().unwrap();
        assert_ne!(third, first);
        assert_ne!(third, second);
    }

    #[test]
    fn w1_a01_allocator_overflow_is_refused() {
        let mut ids = IdAllocator::resume(ProjectId::generate(), u64::MAX);
        assert_eq!(ids.allocate::<ChapterKind>(), None);
    }
}
