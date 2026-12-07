//! Read-only restoration selection over a completed snapshot state.
//! Filesystem publication, source provenance and controller proofs are separate.
use crate::path::BackupPath;
use crate::state::{SnapshotEntry, SnapshotState};
use crate::verified::restore_build::{
    build_selection, SelectionAdapters, SelectionEntry, SelectionLayout,
};
use vstd::prelude::*;

verus! {

#[derive(Clone, Copy, Debug)]
pub struct RestorePlanLimits {
    pub max_roots: usize,
    pub max_state_entries: usize,
    pub max_entries: usize,
    pub max_metadata_bytes: usize,
    pub max_candidate_checks: usize,
}
impl Default for RestorePlanLimits {
    fn default() -> Self {
        Self {
            max_roots: 1024,
            max_state_entries: 10_000_000,
            max_entries: 10_000_000,
            max_metadata_bytes: 256 * 1024 * 1024,
            max_candidate_checks: 16_000_000,
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum RestorePlanError<'a> {
    Limit,
    Allocation,
    EmptySelection,
    /// Position in the caller's selection array.
    MissingSelection {
        index: usize,
    },
    Unsupported {
        path: &'a BackupPath,
    },
}
}

pub type PlannedEntry<'a> = SelectionEntry<'a, SnapshotEntry>;

pub struct RestorePlan<'a> {
    entries: Vec<PlannedEntry<'a>>,
}
impl<'a> RestorePlan<'a> {
    /// Selects the whole state, including a legitimately empty state.
    pub fn all(
        state: &'a SnapshotState,
        limits: RestorePlanLimits,
    ) -> Result<Self, RestorePlanError<'a>> {
        Self::build(state, None, limits)
    }
    /// Selects each root and its descendants, plus required source directory
    /// ancestors. Component identity is preserved; overlaps produce one entry.
    pub fn from_roots(
        state: &'a SnapshotState,
        roots: &[BackupPath],
        limits: RestorePlanLimits,
    ) -> Result<Self, RestorePlanError<'a>> {
        if roots.is_empty() {
            return Err(RestorePlanError::EmptySelection);
        }
        Self::build(state, Some(roots), limits)
    }
    //= docs/parsing-requirements.md#restore-001
    //= type=implementation
    //# A restoration MUST preserve each selected entry's backup-relative path beneath a destination that did not exist when publication began.
    //= docs/parsing-requirements.md#restore-005
    //= type=implementation
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn build(
        state: &'a SnapshotState,
        roots: Option<&[BackupPath]>,
        limits: RestorePlanLimits,
    ) -> Result<Self, RestorePlanError<'a>> {
        // Trusted facts: the snapshot iterator enumerates its unique borrowed
        // rows; lookup and type classification report snapshot facts; std's
        // reservation either fails or returns an empty, adequately sized Vec.
        // All admission, selection, insertion and rejection live in Verus.
        let iter = state
            .entries()
            .map(|(path, entry)| SelectionEntry { path, entry });
        let adapters = SelectionAdapters {
            present: |root: &BackupPath| state.get(root).is_some(),
            supported: |entry: &SnapshotEntry| entry.supported_restore_type(),
            reserve: |capacity| {
                let mut entries = Vec::new();
                entries.try_reserve_exact(capacity).ok()?;
                Some(entries)
            },
        };
        build_selection(
            iter,
            state.len(),
            roots,
            limits,
            SelectionLayout {
                per_entry_bytes: std::mem::size_of::<PlannedEntry<'_>>(),
                overhead_bytes: std::mem::size_of::<Self>(),
            },
            adapters,
        )
        .map(|entries| Self { entries })
    }
    pub fn entries(&self) -> &[PlannedEntry<'a>] {
        &self.entries
    }
}
