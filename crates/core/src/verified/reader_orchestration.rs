//! Composition of reserved scans, successful volume admissions, ordered sets,
//! and the final publication gate. Operation outcomes are supplied observations;
//! this module makes no claims about cryptographic or backend implementations.
use crate::chain::{ChainPlan, SetDescriptor};
use crate::names::ObjectName;
use crate::verified::reader_completion::*;
use crate::verified::reader_volume_scan::*;
use vstd::prelude::*;

verus! {

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReaderProgress {
    pub completion: SetCompletion,
    pub checks: usize,
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReaderSet {
    pub parent: ReaderProgress,
    pub position: usize,
    pub reservation: VolumeScanReservation,
    pub scan: VolumeScanState,
    pub admitted_volumes: usize,
}

pub open spec fn reader_progress_valid(progress: ReaderProgress) -> bool {
    progress.completion.completed <= progress.completion.planned
}

pub open spec fn reader_set_valid(set: ReaderSet) -> bool {
    reader_progress_valid(set.parent)
        && set.position == set.parent.completion.completed
        && set.position < set.parent.completion.planned
        && set.admitted_volumes <= set.scan.cursor.volume_count
        && set.reservation.initial_checks == set.parent.checks
        && set.reservation.planned_checks as int
            == set.scan.cursor.volume_count as int * set.scan.cursor.object_count as int
        && set.reservation.final_checks as int
            == set.reservation.initial_checks as int + set.reservation.planned_checks as int
        && set.scan.cursor.planned_positions == set.reservation.planned_checks
        && set.scan.cursor.next_position <= set.scan.cursor.planned_positions
        && set.scan.scan.checked_objects as int
            == set.parent.checks as int + set.scan.cursor.next_position as int
        && set.admitted_volumes as int * set.scan.cursor.object_count as int
            <= set.scan.cursor.next_position as int
}

pub open spec fn begin_reader_set_model(
    parent: ReaderProgress, position: usize, volumes: usize, objects: usize, limit: usize,
) -> Option<ReaderSet> {
    if position != parent.completion.completed || position >= parent.completion.planned {
        None
    } else {
        match reserve_volume_scan_model(parent.checks, volumes, objects, limit) {
            None => None,
            Some(reservation) => match start_volume_scan_cursor_model(reservation, volumes, objects) {
                None => None,
                Some(cursor) => Some(ReaderSet {
                    parent, position, reservation,
                    scan: VolumeScanState {
                        cursor,
                        scan: VolumeScan { checked_objects: parent.checks, candidate_index: None },
                    },
                    admitted_volumes: 0,
                }),
            },
        }
    }
}

//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
pub fn start_reader(planned: usize) -> (result: ReaderProgress)
    ensures result == (ReaderProgress {
        completion: SetCompletion { planned, completed: 0 }, checks: 0,
    }), reader_progress_valid(result),
{
    ReaderProgress { completion: start_set_completion(planned), checks: 0 }
}

pub open spec fn selected_reader_set_model(
    plan: &ChainPlan, progress: ReaderProgress, position: usize,
) -> Option<(usize, SetDescriptor)> {
    if progress.completion.planned as int == plan.index_values().len()
        && position == progress.completion.completed && position < progress.completion.planned {
        ChainPlan::selected_set_at_model(plan.original_sets(), plan.index_values(), position)
    } else { None }
}

//= docs/parsing-requirements.md#parse-chain-001
//= type=implementation
//# A restorable snapshot MUST be derived from one full set followed by a uniquely selected sequence of incremental sets whose start times equal the preceding end times.
//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
pub fn selected_reader_set(
    plan: &ChainPlan, progress: ReaderProgress, position: usize,
) -> (result: Option<(usize, SetDescriptor)>)
    requires plan.bounded_indices(),
    ensures result == selected_reader_set_model(plan, progress, position),
        result.is_some() ==> position == progress.completion.completed
            && position < progress.completion.planned
            && progress.completion.planned as int == plan.index_values().len(),
{
    if progress.completion.planned != plan.indices().len()
        || position != progress.completion.completed || position >= progress.completion.planned {
        return None;
    }
    plan.selected_set_at(position)
}

//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
pub fn begin_reader_set(
    parent: ReaderProgress, position: usize, volumes: usize, objects: usize, limit: usize,
) -> (result: Option<ReaderSet>)
    ensures
        result == begin_reader_set_model(parent, position, volumes, objects, limit),
        result.is_some() ==> reader_set_valid(result.unwrap()),
{
    if position != parent.completion.completed || position >= parent.completion.planned {
        return None;
    }
    let reservation = reserve_volume_scan(parent.checks, volumes, objects, limit)?;
    let cursor = start_volume_scan_cursor(reservation, volumes, objects)?;
    Some(ReaderSet {
        parent, position, reservation,
        scan: VolumeScanState {
            cursor, scan: VolumeScan { checked_objects: parent.checks, candidate_index: None },
        },
        admitted_volumes: 0,
    })
}

pub open spec fn scan_reader_object_model(
    set: ReaderSet, volume: usize, object: usize,
    name: Option<ObjectName>, descriptor: SetDescriptor, number: u64,
) -> Result<ReaderSet, VolumeScanError> {
    if volume != set.admitted_volumes {
        Err(VolumeScanError::Limit)
    } else {
        match volume_scan_step_model(
            set.scan, volume, object, set.reservation.final_checks, name, descriptor, number,
        ) {
            Err(error) => Err(error),
            Ok(scan) => Ok(ReaderSet { scan, ..set }),
        }
    }
}

//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
pub fn scan_reader_object(
    set: ReaderSet, volume: usize, object: usize,
    name: Option<ObjectName>, descriptor: SetDescriptor, number: u64,
) -> (result: Result<ReaderSet, VolumeScanError>)
    ensures
        result == scan_reader_object_model(set, volume, object, name, descriptor, number),
        match result { Ok(next) => reader_set_valid(set) ==> reader_set_valid(next), Err(_) => true },
{
    if volume != set.admitted_volumes { return Err(VolumeScanError::Limit); }
    let scan = scan_required_volume_object(
        set.scan, volume, object, set.reservation.final_checks, name, descriptor, number,
    )?;
    Ok(ReaderSet { scan, ..set })
}

pub open spec fn reader_volume_candidate_model(set: ReaderSet, volume: usize) -> Option<usize> {
    if volume == set.admitted_volumes
        && volume < set.scan.cursor.volume_count
        && set.scan.cursor.next_position as int
            == (volume as int + 1) * set.scan.cursor.object_count as int
    {
        set.scan.scan.candidate_index
    } else { None }
}

//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
pub fn reader_volume_candidate(set: ReaderSet, volume: usize) -> (result: Option<usize>)
    ensures result == reader_volume_candidate_model(set, volume),
{
    if volume != set.admitted_volumes || volume >= set.scan.cursor.volume_count {
        return None;
    }
    let row_end = volume.checked_add(1)?.checked_mul(set.scan.cursor.object_count)?;
    if set.scan.cursor.next_position != row_end { return None; }
    set.scan.scan.candidate_index
}

pub open spec fn admit_reader_volume_model(
    set: ReaderSet, volume: usize, admission_succeeded: bool, cancelled: bool,
) -> Option<ReaderSet> {
    if !admission_succeeded || cancelled || reader_volume_candidate_model(set, volume).is_none() {
        None
    } else {
        Some(ReaderSet {
            admitted_volumes: (set.admitted_volumes as int + 1) as usize,
            scan: VolumeScanState {
                scan: VolumeScan { candidate_index: None, ..set.scan.scan }, ..set.scan
            },
            ..set
        })
    }
}

// admission_succeeded observes both container and evidence admission. Production
// reaches this call only after both fallible operations have returned success.
//= docs/parsing-requirements.md#parse-multi-003
//= type=implementation
//# The reader MUST establish multipart completion using the reviewed container and manifest boundary rules before reporting a reconstructed file as complete.
//= docs/parsing-requirements.md#parse-env-024
//= type=implementation
//# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
pub fn admit_reader_volume(
    set: ReaderSet, volume: usize, admission_succeeded: bool, cancelled: bool,
) -> (result: Option<ReaderSet>)
    ensures
        result == admit_reader_volume_model(set, volume, admission_succeeded, cancelled),
        reader_set_valid(set) && result.is_some() ==> reader_set_valid(result.unwrap()),
{
    if !admission_succeeded || cancelled || reader_volume_candidate(set, volume).is_none() {
        return None;
    }
    let admitted_volumes = set.admitted_volumes.checked_add(1)?;
    proof {
        if reader_set_valid(set) {
            assert(volume == set.admitted_volumes);
            assert(set.scan.cursor.next_position as int
                == (volume as int + 1) * set.scan.cursor.object_count as int);
            assert(admitted_volumes as int == volume as int + 1);
            assert(admitted_volumes as int * set.scan.cursor.object_count as int
                == set.scan.cursor.next_position as int) by (nonlinear_arith)
                requires
                    set.scan.cursor.next_position as int
                        == (volume as int + 1) * set.scan.cursor.object_count as int,
                    admitted_volumes as int == volume as int + 1;
        }
    }
    Some(ReaderSet {
        admitted_volumes,
        scan: VolumeScanState {
            scan: VolumeScan { candidate_index: None, ..set.scan.scan }, ..set.scan
        },
        ..set
    })
}

pub open spec fn reader_set_ready(set: ReaderSet, assembly: bool, state: bool) -> bool {
    assembly && state
        && set.admitted_volumes == set.scan.cursor.volume_count
        && volume_scan_cursor_complete_model(set.scan.cursor)
        && set.scan.scan.checked_objects == set.reservation.final_checks
}

//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
pub fn reader_set_scans_complete(set: ReaderSet) -> (result: bool)
    ensures result == reader_set_ready(set, true, true),
{
    set.admitted_volumes == set.scan.cursor.volume_count
        && volume_scan_cursor_complete(set.scan.cursor)
        && set.scan.scan.checked_objects == set.reservation.final_checks
}

pub open spec fn commit_reader_set_model(
    set: ReaderSet, assembly: bool, state: bool, cancelled: bool,
) -> Option<ReaderProgress> {
    if !reader_set_ready(set, assembly, state) || cancelled { None } else {
        match advance_set_completion_model(set.parent.completion, set.position, true) {
            None => None,
            Some(completion) => Some(ReaderProgress {
                completion, checks: set.reservation.final_checks,
            }),
        }
    }
}

//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
//= docs/parsing-requirements.md#parse-multi-003
//= type=implementation
//# The reader MUST establish multipart completion using the reviewed container and manifest boundary rules before reporting a reconstructed file as complete.
//= docs/parsing-requirements.md#parse-env-024
//= type=implementation
//# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
pub fn commit_reader_set(
    set: ReaderSet, assembly: bool, state: bool, cancelled: bool,
) -> (result: Option<ReaderProgress>)
    ensures
        result == commit_reader_set_model(set, assembly, state, cancelled),
        result.is_some() ==> reader_progress_valid(result.unwrap()),
{
    if !assembly || !state || !reader_set_scans_complete(set)
    { return None; }
    let completion = commit_set_completion(set.parent.completion, set.position, true, cancelled)?;
    Some(ReaderProgress { completion, checks: set.reservation.final_checks })
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReaderAdmissionError<E> {
    Operation(E),
    Limit,
    Cancelled,
}

pub open spec fn admit_reader_volume_result_model<E>(
    set: ReaderSet, volume: usize, admission: Result<(), E>, cancelled: bool,
) -> Result<ReaderSet, ReaderAdmissionError<E>> {
    match admission {
        Err(error) => Err(ReaderAdmissionError::Operation(error)),
        Ok(()) => if cancelled { Err(ReaderAdmissionError::Cancelled) } else {
            match admit_reader_volume_model(set, volume, true, false) {
                None => Err(ReaderAdmissionError::Limit),
                Some(next) => Ok(next),
            }
        },
    }
}

//= docs/parsing-requirements.md#parse-multi-003
//= type=implementation
//# The reader MUST establish multipart completion using the reviewed container and manifest boundary rules before reporting a reconstructed file as complete.
//= docs/parsing-requirements.md#parse-env-024
//= type=implementation
//# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
pub fn admit_reader_volume_result<E>(
    set: ReaderSet, volume: usize, admission: Result<(), E>, cancelled: bool,
) -> (result: Result<ReaderSet, ReaderAdmissionError<E>>)
    ensures
        result == admit_reader_volume_result_model(set, volume, admission, cancelled),
        admission.is_err() || cancelled ==> result.is_err(),
        match result { Ok(next) => reader_set_valid(set) ==> reader_set_valid(next), Err(_) => true },
{
    match admission {
        Err(error) => Err(ReaderAdmissionError::Operation(error)),
        Ok(()) => {
            if cancelled { return Err(ReaderAdmissionError::Cancelled); }
            match admit_reader_volume(set, volume, true, false) {
                None => Err(ReaderAdmissionError::Limit),
                Some(next) => Ok(next),
            }
        },
    }
}

pub open spec fn commit_reader_set_result_model<T, E>(
    set: ReaderSet, transition: Result<T, E>, cancelled: bool,
) -> Result<(ReaderProgress, T), ReaderAdmissionError<E>> {
    match transition {
        Err(error) => Err(ReaderAdmissionError::Operation(error)),
        Ok(value) => if cancelled { Err(ReaderAdmissionError::Cancelled) } else {
            match commit_reader_set_model(set, true, true, false) {
                None => Err(ReaderAdmissionError::Limit),
                Some(next) => Ok((next, value)),
            }
        },
    }
}

// Return the new state and progress together. A failed assembly/state result
// cannot expose either a completion cursor or a provisional state as success.
//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
//= docs/parsing-requirements.md#parse-env-024
//= type=implementation
//# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
pub fn commit_reader_set_result<T, E>(
    set: ReaderSet, transition: Result<T, E>, cancelled: bool,
) -> (result: Result<(ReaderProgress, T), ReaderAdmissionError<E>>)
    ensures
        result == commit_reader_set_result_model(set, transition, cancelled),
        transition.is_err() || cancelled ==> result.is_err(),
        match result {
            Ok((next, value)) => reader_progress_valid(next) && transition == Ok(value),
            Err(_) => true,
        },
{
    match transition {
        Err(error) => Err(ReaderAdmissionError::Operation(error)),
        Ok(value) => {
            if cancelled { return Err(ReaderAdmissionError::Cancelled); }
            match commit_reader_set(set, true, true, false) {
                None => Err(ReaderAdmissionError::Limit),
                Some(next) => Ok((next, value)),
            }
        },
    }
}

pub open spec fn publish_reader_model<T>(
    progress: ReaderProgress, provisional: Option<T>, cancelled: bool,
) -> Option<T> {
    if snapshot_publication_readiness_model(
        progress.completion, provisional.is_some(), cancelled,
    ).is_some() { provisional } else { None }
}

// The returned value is exactly the provisional value, only at the final gate.
// None is absorbing: failed admission cannot be turned into a publication.
//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
//= docs/parsing-requirements.md#parse-env-024
//= type=implementation
//# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
pub fn publish_reader<T>(
    progress: ReaderProgress, provisional: Option<T>, cancelled: bool,
) -> (result: Option<T>)
    ensures
        result == publish_reader_model(progress, provisional, cancelled),
        result.is_some() ==> progress.completion.completed == progress.completion.planned
            && !cancelled && result == provisional,
        provisional.is_none() || cancelled ==> result.is_none(),
{
    if !set_completion_complete(progress.completion) { return None; }
    snapshot_publication_readiness(progress.completion, provisional.is_some(), cancelled)?;
    provisional
}

/// A set receipt contains observations at the native operation boundary. No
/// event transcript is allocated at runtime; the fold is a specification only.
#[allow(dead_code, reason = "specification-only observations; no runtime transcript allocation")]
pub struct SetCommitObservation {
    pub set: ReaderSet,
    pub assembly: bool,
    pub state: bool,
    pub cancelled: bool,
}

pub open spec fn reader_set_fold_model(
    progress: ReaderProgress, observations: Seq<SetCommitObservation>,
) -> Option<ReaderProgress>
    decreases observations.len(),
{
    if observations.len() == 0 { Some(progress) } else {
        let observation = observations[0];
        if observation.set.parent != progress { None } else {
            match commit_reader_set_model(
                observation.set, observation.assembly, observation.state, observation.cancelled,
            ) {
                None => None,
                Some(next) => reader_set_fold_model(next, observations.drop_first()),
            }
        }
    }
}

/// Independent all-rows condition: no skip, repeat, reordering, failed
/// admission, incomplete scan, or observed cancellation can reach publication.
pub open spec fn reader_set_observations_complete(
    progress: ReaderProgress, observations: Seq<SetCommitObservation>,
) -> bool {
    progress.completion.completed as int + observations.len()
        == progress.completion.planned as int
    && forall |i: int| #![trigger observations[i]] 0 <= i < observations.len() ==> {
        let observation = observations[i];
        observation.set.position as int == progress.completion.completed as int + i
            && reader_set_ready(observation.set, observation.assembly, observation.state)
            && !observation.cancelled
    }
}

pub open spec fn reader_prefix_result(
    initial: ReaderProgress, observations: Seq<SetCommitObservation>, count: int,
) -> ReaderProgress {
    ReaderProgress {
        completion: SetCompletion {
            planned: initial.completion.planned,
            completed: (initial.completion.completed as int + count) as usize,
        },
        checks: if count == 0 { initial.checks }
            else { observations[count - 1].set.reservation.final_checks },
    }
}

/// An independent indexed condition, rather than a restatement of the fold.
/// It also binds cumulative work between successive set receipts.
pub open spec fn reader_set_observations_admitted(
    initial: ReaderProgress, observations: Seq<SetCommitObservation>,
) -> bool {
    initial.completion.completed as int + observations.len() <= initial.completion.planned as int
        && forall |i: int| #![trigger observations[i]] 0 <= i < observations.len() ==> {
            let row = observations[i];
            row.set.parent == reader_prefix_result(initial, observations, i)
                && row.set.position as int == initial.completion.completed as int + i
                && reader_set_ready(row.set, row.assembly, row.state) && !row.cancelled
        }
}

//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
//= docs/parsing-requirements.md#parse-env-024
//= type=implementation
//# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
pub proof fn reader_set_fold_is_exact(
    initial: ReaderProgress, observations: Seq<SetCommitObservation>,
)
    requires reader_progress_valid(initial),
    ensures reader_set_fold_model(initial, observations) ==
        if reader_set_observations_admitted(initial, observations) {
            Some(reader_prefix_result(initial, observations, observations.len() as int))
        } else { None },
    decreases observations.len(),
{
    if observations.len() > 0 {
        let row = observations[0];
        if row.set.parent == initial {
            if let Some(next) = commit_reader_set_model(row.set, row.assembly, row.state, row.cancelled) {
                let tail = observations.drop_first();
                reader_set_fold_is_exact(next, tail);
                assert forall |i: int| #![trigger tail[i]] 0 <= i < tail.len() implies
                    reader_prefix_result(next, tail, i)
                        == reader_prefix_result(initial, observations, i + 1) by {
                    if i > 0 { assert(tail[i - 1] == observations[i]); }
                }
                if reader_set_observations_admitted(initial, observations) {
                    assert forall |i: int| #![trigger tail[i]] 0 <= i < tail.len() implies {
                        let item = tail[i];
                        item.set.parent == reader_prefix_result(next, tail, i)
                            && item.set.position as int == next.completion.completed as int + i
                            && reader_set_ready(item.set, item.assembly, item.state) && !item.cancelled
                    } by { assert(tail[i] == observations[i + 1]); }
                }
                if reader_set_observations_admitted(next, tail) {
                    assert forall |i: int| #![trigger observations[i]] 0 <= i < observations.len() implies {
                        let item = observations[i];
                        item.set.parent == reader_prefix_result(initial, observations, i)
                            && item.set.position as int == initial.completion.completed as int + i
                            && reader_set_ready(item.set, item.assembly, item.state) && !item.cancelled
                    } by { if i > 0 { assert(tail[i - 1] == observations[i]); } }
                }
                assert(reader_set_observations_admitted(initial, observations)
                    == reader_set_observations_admitted(next, tail));
                if tail.len() > 0 { assert(tail[tail.len() - 1] == observations[observations.len() - 1]); }
            } else {
                if reader_set_observations_admitted(initial, observations) {
                    assert(row.set.parent == reader_prefix_result(initial, observations, 0));
                    assert(false);
                }
            }
        } else {
            if reader_set_observations_admitted(initial, observations) {
                assert(row.set.parent == reader_prefix_result(initial, observations, 0));
                assert(false);
            }
        }
    }
}

//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
pub proof fn reader_set_commit_covers_exact_volume_domain(set: ReaderSet)
    requires reader_set_valid(set),
        commit_reader_set_model(set, true, true, false).is_some(),
    ensures
        volume_scan_row_major_domain_model(
            set.scan.cursor.volume_count as int, set.scan.cursor.object_count as int,
        ),
        set.admitted_volumes == set.scan.cursor.volume_count,
        set.scan.cursor.next_position as int
            == set.scan.cursor.volume_count as int * set.scan.cursor.object_count as int,
        commit_reader_set_model(set, true, true, false).unwrap().checks as int
            == set.parent.checks as int
                + set.scan.cursor.volume_count as int * set.scan.cursor.object_count as int,
{
    volume_scan_row_major_domain_is_exact(
        set.scan.cursor.volume_count as int, set.scan.cursor.object_count as int,
    );
}

pub open spec fn reader_orchestration_publication_model<T>(
    initial: ReaderProgress, observations: Seq<SetCommitObservation>,
    provisional: Option<T>, cancelled: bool,
) -> Option<T> {
    match reader_set_fold_model(initial, observations) {
        None => None,
        Some(progress) => publish_reader_model(progress, provisional, cancelled),
    }
}

//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
//= docs/parsing-requirements.md#parse-multi-003
//= type=implementation
//# The reader MUST establish multipart completion using the reviewed container and manifest boundary rules before reporting a reconstructed file as complete.
//= docs/parsing-requirements.md#parse-env-024
//= type=implementation
//# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
pub proof fn reader_orchestration_publication_is_exact<T>(
    initial: ReaderProgress, observations: Seq<SetCommitObservation>,
    provisional: Option<T>, cancelled: bool,
)
    requires reader_progress_valid(initial),
    ensures reader_orchestration_publication_model(initial, observations, provisional, cancelled)
        == if reader_set_observations_admitted(initial, observations)
            && initial.completion.completed as int + observations.len()
                == initial.completion.planned as int
            && !cancelled { provisional } else { None },
{
    reader_set_fold_is_exact(initial, observations);
}

//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
pub proof fn reader_publication_covers_every_volume_scan<T>(
    initial: ReaderProgress, observations: Seq<SetCommitObservation>,
    provisional: Option<T>, cancelled: bool,
)
    requires
        reader_progress_valid(initial),
        forall |i: int| #![trigger observations[i]] 0 <= i < observations.len()
            ==> reader_set_valid(observations[i].set),
        reader_orchestration_publication_model(initial, observations, provisional, cancelled).is_some(),
    ensures
        reader_set_observations_complete(initial, observations),
        forall |i: int| #![trigger observations[i]] 0 <= i < observations.len() ==> {
            let set = observations[i].set;
            volume_scan_row_major_domain_model(
                set.scan.cursor.volume_count as int, set.scan.cursor.object_count as int,
            )
                && set.admitted_volumes == set.scan.cursor.volume_count
                && set.scan.cursor.next_position == set.reservation.planned_checks
                && set.scan.scan.checked_objects == set.reservation.final_checks
        },
{
    reader_orchestration_publication_is_exact(initial, observations, provisional, cancelled);
    assert forall |i: int| #![trigger observations[i]] 0 <= i < observations.len() implies {
        let set = observations[i].set;
        volume_scan_row_major_domain_model(
            set.scan.cursor.volume_count as int, set.scan.cursor.object_count as int,
        )
            && set.admitted_volumes == set.scan.cursor.volume_count
            && set.scan.cursor.next_position == set.reservation.planned_checks
            && set.scan.scan.checked_objects == set.reservation.final_checks
    } by {
        let row = observations[i];
        reader_set_commit_covers_exact_volume_domain(row.set);
    }
}

//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
//= docs/parsing-requirements.md#parse-env-024
//= type=implementation
//# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
pub proof fn reader_set_fold_publication_requires_every_admission(
    progress: ReaderProgress, observations: Seq<SetCommitObservation>,
)
    requires reader_progress_valid(progress),
    ensures match reader_set_fold_model(progress, observations) {
        None => true,
        Some(final_progress) =>
            final_progress.completion.planned == progress.completion.planned
            && final_progress.completion.completed as int
                == progress.completion.completed as int + observations.len()
            && (final_progress.completion.completed == final_progress.completion.planned
                ==> reader_set_observations_complete(progress, observations)),
    },
    decreases observations.len(),
{
    if observations.len() > 0 {
        let observation = observations[0];
        if observation.set.parent == progress {
            if let Some(next) = commit_reader_set_model(
                observation.set, observation.assembly, observation.state, observation.cancelled,
            ) {
                reader_set_fold_publication_requires_every_admission(next, observations.drop_first());
                if let Some(final_progress) = reader_set_fold_model(next, observations.drop_first()) {
                    if final_progress.completion.completed == final_progress.completion.planned {
                        assert forall |i: int| #![trigger observations[i]] 0 <= i < observations.len() implies {
                            let row = observations[i];
                            row.set.position as int == progress.completion.completed as int + i
                                && reader_set_ready(row.set, row.assembly, row.state) && !row.cancelled
                        } by {
                            if i > 0 {
                                assert(observations.drop_first()[i - 1] == observations[i]);
                            }
                        }
                    }
                }
            }
        }
    }
}

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::{Envelope, ObjectKind, Timestamp};

    fn manifest() -> SetDescriptor {
        SetDescriptor::from_manifest_name(ObjectName {
            kind: ObjectKind::FullManifest,
            start: Timestamp(100),
            end: Timestamp(100),
            volume: None,
            envelope: Envelope::Plain,
            partial: false,
            short: false,
        })
        .unwrap()
    }

    fn volume(number: u64) -> ObjectName {
        ObjectName {
            kind: ObjectKind::FullVolume,
            start: Timestamp(100),
            end: Timestamp(100),
            volume: Some(number),
            envelope: Envelope::Plain,
            partial: false,
            short: false,
        }
    }

    fn scan_row(set: ReaderSet, index: usize) -> ReaderSet {
        let set = scan_reader_object(set, index, 0, None, manifest(), 1).unwrap();
        scan_reader_object(set, index, 1, Some(volume(1)), manifest(), 1).unwrap()
    }

    #[test]
    //= docs/parsing-requirements.md#parse-chain-002
    //= type=test
    //# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
    //= docs/parsing-requirements.md#parse-gen-005
    //= type=test
    //# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
    //= docs/parsing-requirements.md#parse-env-024
    //= type=test
    //# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
    fn composed_reader_requires_every_set_volume_and_final_gate() {
        let mut progress = start_reader(3);
        assert_eq!(publish_reader(progress, Some(42), false), None);
        for (position, count) in [2, 1, 2].into_iter().enumerate() {
            let mut set = begin_reader_set(progress, position, count, 2, 10).unwrap();
            for index in 0..count {
                assert!(commit_reader_set_result(set, Ok::<_, u8>(42), false).is_err());
                set = scan_row(set, index);
                assert_eq!(reader_volume_candidate(set, index), Some(1));
                set = admit_reader_volume_result(set, index, Ok::<_, u8>(()), false).unwrap();
            }
            let (next, value) = commit_reader_set_result(set, Ok::<_, u8>(42), false).unwrap();
            assert_eq!(value, 42);
            progress = next;
            assert_eq!(progress.completion.completed, position + 1);
        }
        assert_eq!(progress.checks, 10);
        assert_eq!(
            publish_reader(progress, Some((42, "evidence")), false),
            Some((42, "evidence"))
        );
        assert_eq!(publish_reader(progress, Some(42), true), None);
        assert_eq!(publish_reader::<u8>(progress, None, false), None);
        assert!(begin_reader_set(progress, 3, 1, 2, 12).is_none());
    }

    #[test]
    //= docs/parsing-requirements.md#parse-chain-002
    //= type=test
    //# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
    //= docs/parsing-requirements.md#parse-gen-005
    //= type=test
    //# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
    fn composed_reader_rejects_skipped_repeated_and_unadmitted_rows() {
        let progress = start_reader(2);
        assert!(begin_reader_set(progress, 1, 2, 2, 8).is_none());
        let initial = begin_reader_set(progress, 0, 2, 2, 8).unwrap();
        assert_eq!(
            scan_reader_object(initial, 1, 0, None, manifest(), 1),
            Err(VolumeScanError::Limit)
        );
        assert_eq!(
            scan_reader_object(initial, 0, 1, None, manifest(), 1),
            Err(VolumeScanError::Limit)
        );
        assert!(admit_reader_volume_result(initial, 0, Ok::<_, u8>(()), false).is_err());
        let first = scan_reader_object(initial, 0, 0, None, manifest(), 1).unwrap();
        assert_eq!(
            scan_reader_object(first, 0, 0, None, manifest(), 1),
            Err(VolumeScanError::Limit)
        );
        let row = scan_row(initial, 0);
        assert_eq!(
            scan_reader_object(row, 1, 0, None, manifest(), 1),
            Err(VolumeScanError::Limit)
        );
        let admitted = admit_reader_volume_result(row, 0, Ok::<_, u8>(()), false).unwrap();
        assert!(admit_reader_volume_result(admitted, 0, Ok::<_, u8>(()), false).is_err());
        assert!(commit_reader_set_result(admitted, Ok::<_, u8>(42), false).is_err());
        let row = scan_row(admitted, 1);
        let admitted = admit_reader_volume_result(row, 1, Ok::<_, u8>(()), false).unwrap();
        let (next, _) = commit_reader_set_result(admitted, Ok::<_, u8>(42), false).unwrap();
        assert!(begin_reader_set(next, 0, 0, 2, 8).is_none());
        assert!(publish_reader(next, Some(42), false).is_none());
    }

    #[test]
    //= docs/parsing-requirements.md#parse-multi-003
    //= type=test
    //# The reader MUST establish multipart completion using the reviewed container and manifest boundary rules before reporting a reconstructed file as complete.
    //= docs/parsing-requirements.md#parse-env-024
    //= type=test
    //# The reader MUST return a completed immutable snapshot and its authentication evidence only after every required manifest, normalized data volume, container, multipart completion and state transition succeeds under one unchanged policy and final cancellation check.
    fn composed_reader_preserves_operation_errors_and_rejects_cancellation() {
        let set = scan_row(begin_reader_set(start_reader(1), 0, 1, 2, 2).unwrap(), 0);
        assert_eq!(
            admit_reader_volume_result(set, 0, Err(17u8), false),
            Err(ReaderAdmissionError::Operation(17))
        );
        assert_eq!(
            admit_reader_volume_result(set, 0, Err(17u8), true),
            Err(ReaderAdmissionError::Operation(17))
        );
        assert_eq!(
            admit_reader_volume_result(set, 0, Ok::<_, u8>(()), true),
            Err(ReaderAdmissionError::Cancelled)
        );
        let set = admit_reader_volume_result(set, 0, Ok::<_, u8>(()), false).unwrap();
        assert_eq!(
            commit_reader_set_result::<u8, _>(set, Err(23u8), false),
            Err(ReaderAdmissionError::Operation(23))
        );
        assert_eq!(
            commit_reader_set_result::<u8, _>(set, Err(23u8), true),
            Err(ReaderAdmissionError::Operation(23))
        );
        assert_eq!(
            commit_reader_set_result(set, Ok::<_, u8>(42), true),
            Err(ReaderAdmissionError::Cancelled)
        );
        assert!(commit_reader_set(set, false, true, false).is_none());
        assert!(commit_reader_set(set, true, false, false).is_none());
    }

    #[test]
    //= docs/parsing-requirements.md#parse-chain-002
    //= type=test
    //# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
    //= docs/parsing-requirements.md#parse-gen-005
    //= type=test
    //# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
    fn composed_reader_rejects_missing_duplicate_and_unreserved_work() {
        let progress = start_reader(2);
        assert!(begin_reader_set(progress, 0, 2, 2, 3).is_none());
        assert!(begin_reader_set(progress, 0, usize::MAX, 2, usize::MAX).is_none());
        let set = begin_reader_set(progress, 0, 1, 2, 2).unwrap();
        let missing = scan_reader_object(set, 0, 0, None, manifest(), 1).unwrap();
        let missing = scan_reader_object(missing, 0, 1, None, manifest(), 1).unwrap();
        assert_eq!(reader_volume_candidate(missing, 0), None);
        assert!(admit_reader_volume_result(missing, 0, Ok::<_, u8>(()), false).is_err());
        let duplicate = scan_reader_object(set, 0, 0, Some(volume(1)), manifest(), 1).unwrap();
        assert_eq!(
            scan_reader_object(duplicate, 0, 1, Some(volume(1)), manifest(), 1),
            Err(VolumeScanError::Duplicate)
        );
        let complete =
            admit_reader_volume_result(scan_row(set, 0), 0, Ok::<_, u8>(()), false).unwrap();
        let (next, _) = commit_reader_set_result(complete, Ok::<_, u8>(42), false).unwrap();
        assert!(begin_reader_set(next, 1, 1, 2, 3).is_none());
        assert!(begin_reader_set(next, 1, 1, 2, 4).is_some());
    }
}
