//! Whole selection controller. Snapshot iteration/lookup, supported-type facts,
//! and fallible reservation are supplied by the narrow native adapter.
#![allow(clippy::len_zero)]
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

verus! {

use crate::path::BackupPath;
use crate::restore_plan::{RestorePlanError, RestorePlanLimits};
use super::restore_plan_accounting::restore_plan_metadata_admission;
#[cfg(verus_keep_ghost)]
use super::restore_plan_accounting::restore_plan_metadata_admission_model;
use super::restore_selection::scan_roots_for_path;
#[cfg(verus_keep_ghost)]
use super::restore_selection::{entry_selected_model, scan_roots_for_path_model, first_selected_root};

pub struct SelectionEntry<'a, E> {
    pub(crate) path: &'a BackupPath,
    pub(crate) entry: &'a E,
}

impl<'a, E> SelectionEntry<'a, E> {
    pub closed spec fn path_value(&self) -> &'a BackupPath { self.path }
    pub closed spec fn entry_value(&self) -> &'a E { self.entry }
    pub fn path(&self) -> (result: &'a BackupPath)
        ensures result == self.path_value(),
    { self.path }
    pub fn entry(&self) -> (result: &'a E)
        ensures result == self.entry_value(),
    { self.entry }
}

/// Each callback wraps one documented native boundary; none owns a loop.
pub struct SelectionAdapters<C, T, R> {
    pub present: C,
    pub supported: T,
    pub reserve: R,
}

#[derive(Clone, Copy)]
pub struct SelectionLayout {
    pub per_entry_bytes: usize,
    pub overhead_bytes: usize,
}

pub(crate) open spec fn supported_model<'a, E, T: Fn(&'a E) -> bool>(supported: T, entry: &'a E) -> bool {
    choose|b: bool| supported.ensures((entry,), b)
}

pub(crate) open spec fn selected(roots: Option<Seq<BackupPath>>, path: Seq<Seq<u8>>) -> bool {
    match roots {
        None => true,
        Some(roots) => exists|i: int| 0 <= i < roots.len() && entry_selected_model(roots[i]@, path),
    }
}

pub(crate) open spec fn root_scan(
    roots: Option<Seq<BackupPath>>, path: Seq<Seq<u8>>, checks: usize, maximum: usize,
) -> Option<(bool, usize)> {
    match roots {
        Some(roots) => scan_roots_for_path_model(roots, path, checks, maximum),
        None => if checks < usize::MAX && checks < maximum {
            Some((true, (checks + 1) as usize))
        } else { None },
    }
}

/// Bridge the proved first-match scan to set membership, without redoing any
/// path comparisons or the executable root-scan proof.
proof fn scan_membership(roots: Option<Seq<BackupPath>>, path: Seq<Seq<u8>>, checks: usize, maximum: usize)
    ensures match root_scan(roots, path, checks, maximum) {
        Some((included, _)) => included == selected(roots, path),
        None => true,
    },
{
    if let Some(roots) = roots {
        let matches = roots.map_values(|root: BackupPath| entry_selected_model(root@, path));
        matches.index_of_first_ensures(true);
        let k = first_selected_root(roots, path);
        if k < roots.len() {
            assert(entry_selected_model(roots[k]@, path));
        } else {
            assert forall|i: int| 0 <= i < roots.len()
                implies !entry_selected_model(roots[i]@, path) by {
                assert(!matches[i]);
            }
        }
    }
}

pub(crate) open spec fn unique_paths<'a, E>(rows: Seq<SelectionEntry<'a, E>>) -> bool {
    forall|i: int, j: int| 0 <= i < j < rows.len() ==> rows[i].path@ != rows[j].path@
}

proof fn projection_unique<'a, E>(
    rows: Seq<SelectionEntry<'a, E>>, chosen: Seq<SelectionEntry<'a, E>>, origins: Seq<int>,
)
    requires
        origins.len() == chosen.len(),
        forall|i: int| #![trigger origins[i]] 0 <= i < origins.len() ==> 0 <= origins[i] < rows.len()
            && chosen[i] == rows[origins[i]],
        forall|i: int, j: int| #![trigger origins[i], origins[j]] 0 <= i < j < origins.len() ==> origins[i] < origins[j],
    ensures unique_paths(rows) ==> unique_paths(chosen),
{
    if unique_paths(rows) {
        assert forall|i: int, j: int| 0 <= i < j < chosen.len()
            implies chosen[i].path@ != chosen[j].path@ by {
            assert(0 <= origins[i] < rows.len());
            assert(0 <= origins[j] < rows.len());
            assert(chosen[i] == rows[origins[i]]);
            assert(chosen[j] == rows[origins[j]]);
            assert(origins[i] < origins[j]);
            assert(rows[origins[i]].path@ != rows[origins[j]].path@);
        }
    }
}

/// A left-to-right fold with the exact first-error precedence. Allocation is
/// an explicit environment fact; every other result is determined by inputs.
pub(crate) open spec fn selection_fold<'a, E>(
    rows: Seq<SelectionEntry<'a, E>>, types: Seq<bool>, roots: Option<Seq<BackupPath>>,
    limits: RestorePlanLimits, index: int, checks: usize, chosen: Seq<SelectionEntry<'a, E>>,
) -> Result<Seq<SelectionEntry<'a, E>>, RestorePlanError<'a>>
    decreases rows.len() - index,
{
    if index >= rows.len() { Ok(chosen) }
    else {
        match root_scan(roots, rows[index].path@, checks, limits.max_candidate_checks) {
            None => Err(RestorePlanError::Limit),
            Some((included, next_checks)) => {
                if included && !types[index] { Err(RestorePlanError::Unsupported { path: rows[index].path }) }
                else if included && chosen.len() >= limits.max_entries { Err(RestorePlanError::Limit) }
                else { selection_fold(rows, types, roots, limits, index + 1, next_checks,
                    if included { chosen.push(rows[index]) } else { chosen }) }
            },
        }
    }
}

pub(crate) open spec fn missing_root<'a, E>(rows: Seq<SelectionEntry<'a, E>>, roots: Seq<BackupPath>) -> Option<int> {
    roots.map_values(|root: BackupPath| !(exists|i: int| 0 <= i < rows.len()
        && rows[i].path@ == root@)).index_of_first(true)
}

pub(crate) open spec fn selection_admitted<'a, E>(
    rows: Seq<SelectionEntry<'a, E>>, roots: Option<Seq<BackupPath>>,
    limits: RestorePlanLimits, layout: SelectionLayout,
) -> bool {
    rows.len() <= limits.max_state_entries
        && (match roots { None => true, Some(r) => r.len() <= limits.max_roots && missing_root(rows, r).is_none() })
        && restore_plan_metadata_admission_model(rows.len() as usize, limits.max_entries,
            layout.per_entry_bytes, layout.overhead_bytes, limits.max_metadata_bytes).is_some()
}

pub(crate) open spec fn restore_plan_selection_model<'a, E>(
    rows: Seq<SelectionEntry<'a, E>>, types: Seq<bool>, roots: Option<Seq<BackupPath>>,
    limits: RestorePlanLimits, per_entry_bytes: usize, overhead_bytes: usize, allocation_ok: bool,
) -> Result<Seq<SelectionEntry<'a, E>>, RestorePlanError<'a>> {
    if rows.len() > limits.max_state_entries { Err(RestorePlanError::Limit) }
    else if roots.is_some() && roots.unwrap().len() > limits.max_roots { Err(RestorePlanError::Limit) }
    else if roots.is_some() && missing_root(rows, roots.unwrap()).is_some() {
        Err(RestorePlanError::MissingSelection { index: missing_root(rows, roots.unwrap()).unwrap() as usize })
    } else if restore_plan_metadata_admission_model(rows.len() as usize, limits.max_entries,
        per_entry_bytes, overhead_bytes, limits.max_metadata_bytes).is_none() {
        Err(RestorePlanError::Limit)
    } else if !allocation_ok { Err(RestorePlanError::Allocation) }
    else { selection_fold(rows, types, roots, limits, 0, 0, Seq::empty()) }
}

//= docs/parsing-requirements.md#restore-001
//= type=implementation
//# A restoration MUST preserve each selected entry's backup-relative path beneath a destination that did not exist when publication began.
//= docs/parsing-requirements.md#restore-005
//= type=implementation
//# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
pub(crate) fn build_selection<'a, E: 'a, I, C, T, R>(
    iter: I, count: usize, roots: Option<&[BackupPath]>, limits: RestorePlanLimits,
    layout: SelectionLayout, adapters: SelectionAdapters<C, T, R>,
) -> (result: Result<Vec<SelectionEntry<'a, E>>, RestorePlanError<'a>>)
    where
        I: Iterator<Item = SelectionEntry<'a, E>>,
        C: Fn(&BackupPath) -> bool,
        T: Fn(&'a E) -> bool,
        R: Fn(usize) -> Option<Vec<SelectionEntry<'a, E>>>,
    requires
        iter.obeys_prophetic_iter_laws(), iter.remaining().len() == count,
        forall|root: &BackupPath| adapters.present.requires((root,)),
        forall|root: &BackupPath, b: bool| adapters.present.ensures((root,), b)
            ==> b == (exists|i: int| 0 <= i < iter.remaining().len()
                && iter.remaining()[i].path@ == root@),
        forall|i: int| 0 <= i < count ==> adapters.supported.requires((iter.remaining()[i].entry,)),
        forall|entry: &'a E, b: bool| adapters.supported.ensures((entry,), b)
            ==> b == supported_model(adapters.supported, entry),
        selection_admitted(iter.remaining(), match roots { Some(r) => Some(r@), None => None }, limits, layout)
            ==> adapters.reserve.requires((if count <= limits.max_entries { count } else { limits.max_entries },)),
        forall|capacity: usize, value: Option<Vec<SelectionEntry<'a, E>>>|
            adapters.reserve.ensures((capacity,), value) && value.is_some()
                ==> value.unwrap()@ == Seq::<SelectionEntry<'a, E>>::empty(),
    ensures
        (match result { Ok(entries) => Ok(entries@), Err(error) => Err(error) })
            == restore_plan_selection_model(iter.remaining(),
                iter.remaining().map_values(|row: SelectionEntry<'a, E>| supported_model(adapters.supported, row.entry)),
                match roots { Some(r) => Some(r@), None => None }, limits, layout.per_entry_bytes, layout.overhead_bytes,
                !matches!(result, Err(RestorePlanError::Allocation))),
        match result {
            Ok(entries) => entries@ == iter.remaining().filter(|row: SelectionEntry<'a, E>|
                selected(match roots { Some(r) => Some(r@), None => None }, row.path@))
                && (unique_paths(iter.remaining()) ==> unique_paths(entries@)),
            Err(_) => true,
        },
{
    let ghost rows = iter.remaining();
    let ghost types = rows.map_values(|row: SelectionEntry<'a, E>| supported_model(adapters.supported, row.entry));
    let ghost root_model = match roots { Some(r) => Some(r@), None => None };
    let per_entry_bytes = layout.per_entry_bytes;
    let overhead_bytes = layout.overhead_bytes;
    if count > limits.max_state_entries { return Err(RestorePlanError::Limit); }
    if let Some(selected_roots) = roots {
        if selected_roots.len() > limits.max_roots { return Err(RestorePlanError::Limit); }
        let ghost absent = selected_roots@.map_values(|root: BackupPath| !(exists|i: int| 0 <= i < rows.len()
            && rows[i].path@ == root@));
        proof { absent.index_of_first_ensures(true); }
        let mut index = 0usize;
        while index < selected_roots.len()
            invariant
                index <= selected_roots.len(),
                count == rows.len(), count <= limits.max_state_entries,
                selected_roots.len() <= limits.max_roots,
                roots == Some(selected_roots),
                per_entry_bytes == layout.per_entry_bytes, overhead_bytes == layout.overhead_bytes,
                rows == iter.remaining(),
                absent == selected_roots@.map_values(|root: BackupPath| !(exists|i: int| 0 <= i < rows.len()
                    && rows[i].path@ == root@)),
                forall|root: &BackupPath| adapters.present.requires((root,)),
                forall|root: &BackupPath, b: bool| adapters.present.ensures((root,), b)
                    ==> b == (exists|i: int| 0 <= i < rows.len() && rows[i].path@ == root@),
                forall|i: int| 0 <= i < index ==> !absent[i],
            decreases selected_roots.len() - index,
        {
            proof { absent.index_of_first_ensures(true); }
            if !(adapters.present)(&selected_roots[index]) {
                assert(absent[index as int]);
                assert(absent.index_of_first(true) == Some(index as int));
                return Err(RestorePlanError::MissingSelection { index });
            }
            index += 1;
        }
        assert(absent.index_of_first(true).is_none());
    }
    if restore_plan_metadata_admission(count, limits.max_entries, per_entry_bytes,
        overhead_bytes, limits.max_metadata_bytes).is_none() {
        return Err(RestorePlanError::Limit);
    }
    let capacity = count.min(limits.max_entries);
    assert(selection_admitted(rows, root_model, limits, layout));
    let mut entries = match (adapters.reserve)(capacity) {
        Some(entries) => entries,
        None => return Err(RestorePlanError::Allocation),
    };
    let ghost outcome = selection_fold(rows, types, root_model, limits, 0, 0, Seq::empty());
    let mut index = 0usize;
    let mut checks = 0usize;
    let mut cursor = iter;
    let ghost predicate = |row: SelectionEntry<'a, E>| selected(root_model, row.path@);
    let ghost origins = Seq::<int>::empty();
    proof { reveal(Seq::filter); }
    while index < count
        invariant
            index <= count == rows.len(),
            rows == iter.remaining(),
            predicate == (|row: SelectionEntry<'a, E>| selected(root_model, row.path@)),
            entries@ == rows.take(index as int).filter(predicate),
            origins.len() == entries.len(),
            forall|i: int| #![trigger origins[i]] 0 <= i < origins.len() ==> 0 <= origins[i] < index
                && entries@[i] == rows[origins[i]],
            forall|i: int, j: int| #![trigger origins[i], origins[j]] 0 <= i < j < origins.len() ==> origins[i] < origins[j],
            root_model == (match roots { Some(r) => Some(r@), None => None }),
            per_entry_bytes == layout.per_entry_bytes, overhead_bytes == layout.overhead_bytes,
            forall|i: int| 0 <= i < count ==> adapters.supported.requires((rows[i].entry,)),
            forall|entry: &'a E, b: bool| adapters.supported.ensures((entry,), b)
                ==> b == supported_model(adapters.supported, entry),
            types == rows.map_values(|row: SelectionEntry<'a, E>| supported_model(adapters.supported, row.entry)),
            cursor.obeys_prophetic_iter_laws(),
            cursor.remaining() == rows.skip(index as int),
            outcome == selection_fold(rows, types, root_model, limits, index as int, checks, entries@),
            outcome == restore_plan_selection_model(rows, types, root_model, limits,
                per_entry_bytes, overhead_bytes, true),
        decreases count - index,
    {
        reveal(selection_fold);
        let item = match cursor.next() {
            Some(item) => item,
            None => { assert(false); return Err(RestorePlanError::Limit); },
        };
        assert(item == rows[index as int]);
        let (included, next_checks) = if let Some(roots) = roots {
            match scan_roots_for_path(roots, item.path, checks, limits.max_candidate_checks) {
                Some(value) => value,
                None => return Err(RestorePlanError::Limit),
            }
        } else {
            if checks == usize::MAX || checks >= limits.max_candidate_checks {
                return Err(RestorePlanError::Limit);
            }
            (true, checks + 1)
        };
        proof {
            scan_membership(root_model, item.path@, checks, limits.max_candidate_checks);
            assert(included == predicate(item));
            assert(rows.take(index as int + 1) =~= rows.take(index as int).push(item));
            rows.take(index as int).lemma_filter_push(item, predicate);
        }
        if included {
            if !(adapters.supported)(item.entry) {
                return Err(RestorePlanError::Unsupported { path: item.path });
            }
            if entries.len() >= limits.max_entries { return Err(RestorePlanError::Limit); }
            entries.push(item);
            proof { origins = origins.push(index as int); }
        }
        checks = next_checks;
        index += 1;
    }
    reveal(selection_fold);
    proof {
        assert(rows.take(rows.len() as int) =~= rows);
        assert(entries@ == rows.filter(predicate));
        projection_unique(rows, entries@, origins);
        assert(unique_paths(iter.remaining()) ==> unique_paths(entries@));
        assert(predicate =~= (|row: SelectionEntry<'a, E>|
            selected(match roots { Some(r) => Some(r@), None => None }, row.path@)));
        assert(entries@ == iter.remaining().filter(|row: SelectionEntry<'a, E>|
            selected(match roots { Some(r) => Some(r@), None => None }, row.path@)));
    }
    Ok(entries)
}

}

#[cfg(test)]
mod tests {
    use super::{build_selection, SelectionAdapters, SelectionEntry, SelectionLayout};
    use crate::path::BackupPath;
    use crate::restore_plan::{RestorePlanError, RestorePlanLimits};
    use std::cell::RefCell;

    struct Probe {
        events: RefCell<Vec<&'static str>>,
        allocation_ok: bool,
    }
    impl Probe {
        fn new(allocation_ok: bool) -> Self {
            Self {
                events: RefCell::new(Vec::new()),
                allocation_ok,
            }
        }
        fn build<'a>(
            &self,
            paths: &'a [BackupPath],
            types: &'a [bool],
            roots: Option<&[BackupPath]>,
            limits: RestorePlanLimits,
        ) -> Result<Vec<SelectionEntry<'a, bool>>, RestorePlanError<'a>> {
            let iter = paths.iter().zip(types).map(|(path, entry)| {
                self.events.borrow_mut().push("next");
                SelectionEntry { path, entry }
            });
            build_selection(
                iter,
                paths.len(),
                roots,
                limits,
                SelectionLayout {
                    per_entry_bytes: std::mem::size_of::<SelectionEntry<'_, bool>>(),
                    overhead_bytes: std::mem::size_of::<Vec<SelectionEntry<'_, bool>>>(),
                },
                SelectionAdapters {
                    present: |root: &BackupPath| {
                        self.events.borrow_mut().push("lookup");
                        paths.contains(root)
                    },
                    supported: |entry: &bool| {
                        self.events.borrow_mut().push("supported");
                        *entry
                    },
                    reserve: |capacity| {
                        self.events.borrow_mut().push("reserve");
                        if !self.allocation_ok {
                            return None;
                        }
                        let mut entries = Vec::new();
                        entries.try_reserve_exact(capacity).ok()?;
                        Some(entries)
                    },
                },
            )
        }
    }
    fn path(bytes: &[u8]) -> BackupPath {
        BackupPath::parse(bytes, false, 1024, 32).unwrap()
    }

    #[test]
    //= docs/parsing-requirements.md#restore-001
    //= type=test
    //# A restoration MUST preserve each selected entry's backup-relative path beneath a destination that did not exist when publication began.
    fn whole_build_admission_precedes_allocation_and_iteration() {
        let paths = [path(b"a")];
        let roots = [path(b"a"), path(b"missing"), path(b"a")];
        let defaults = RestorePlanLimits::default();
        for limits in [
            RestorePlanLimits {
                max_state_entries: 0,
                ..defaults
            },
            RestorePlanLimits {
                max_roots: 0,
                ..defaults
            },
        ] {
            let probe = Probe::new(false);
            assert!(matches!(
                probe.build(&paths, &[false], Some(&roots), limits),
                Err(RestorePlanError::Limit)
            ));
            assert!(probe.events.borrow().is_empty());
        }
        let probe = Probe::new(false);
        assert!(matches!(
            probe.build(&paths, &[false], Some(&roots), defaults),
            Err(RestorePlanError::MissingSelection { index: 1 })
        ));
        assert_eq!(*probe.events.borrow(), ["lookup", "lookup"]);
        let probe = Probe::new(false);
        assert!(matches!(
            probe.build(
                &paths,
                &[false],
                None,
                RestorePlanLimits {
                    max_metadata_bytes: 0,
                    ..defaults
                }
            ),
            Err(RestorePlanError::Limit)
        ));
        assert!(probe.events.borrow().is_empty());
        let probe = Probe::new(false);
        assert!(matches!(
            probe.build(&paths, &[false], None, defaults),
            Err(RestorePlanError::Allocation)
        ));
        assert_eq!(*probe.events.borrow(), ["reserve"]);
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn whole_build_candidate_and_unsupported_errors_have_exact_precedence() {
        let paths = [path(b"a")];
        let defaults = RestorePlanLimits {
            max_entries: 0,
            ..RestorePlanLimits::default()
        };
        let probe = Probe::new(true);
        assert!(matches!(
            probe.build(
                &paths,
                &[false],
                None,
                RestorePlanLimits {
                    max_candidate_checks: 0,
                    ..defaults
                }
            ),
            Err(RestorePlanError::Limit)
        ));
        assert_eq!(*probe.events.borrow(), ["reserve", "next"]);
        let probe = Probe::new(true);
        assert!(
            matches!(probe.build(&paths, &[false], None, defaults), Err(RestorePlanError::Unsupported { path }) if std::ptr::eq(path, &paths[0]))
        );
        assert_eq!(*probe.events.borrow(), ["reserve", "next", "supported"]);
        let probe = Probe::new(true);
        assert!(matches!(
            probe.build(&paths, &[true], None, defaults),
            Err(RestorePlanError::Limit)
        ));
        assert_eq!(*probe.events.borrow(), ["reserve", "next", "supported"]);
    }

    #[test]
    //= docs/parsing-requirements.md#restore-001
    //= type=test
    //# A restoration MUST preserve each selected entry's backup-relative path beneath a destination that did not exist when publication began.
    fn whole_build_overlap_is_one_ordered_pass_with_exact_scan_budget() {
        let paths = [path(b"a"), path(b"a/b"), path(b"a0"), path(b"b")];
        let types = [true, true, false, false];
        let roots = [path(b"a/b"), path(b"a"), path(b"a/b")];
        let limits = RestorePlanLimits {
            max_entries: 2,
            max_candidate_checks: 8,
            ..RestorePlanLimits::default()
        };
        let probe = Probe::new(true);
        let entries = probe.build(&paths, &types, Some(&roots), limits).unwrap();
        assert_eq!(entries.len(), 2);
        for (index, entry) in entries.iter().enumerate() {
            assert!(std::ptr::eq(entry.path(), &paths[index]));
            assert!(std::ptr::eq(entry.entry(), &types[index]));
        }
        assert_eq!(
            *probe.events.borrow(),
            [
                "lookup",
                "lookup",
                "lookup",
                "reserve",
                "next",
                "supported",
                "next",
                "supported",
                "next",
                "next"
            ]
        );
        assert!(matches!(
            Probe::new(true).build(
                &paths,
                &types,
                Some(&roots),
                RestorePlanLimits {
                    max_candidate_checks: 7,
                    ..limits
                }
            ),
            Err(RestorePlanError::Limit)
        ));
    }

    #[test]
    fn whole_build_empty_state_and_internal_empty_roots_do_not_charge_candidates() {
        let limits = RestorePlanLimits {
            max_candidate_checks: 0,
            ..RestorePlanLimits::default()
        };
        let probe = Probe::new(true);
        assert!(probe.build(&[], &[], None, limits).unwrap().is_empty());
        assert_eq!(*probe.events.borrow(), ["reserve"]);
        let probe = Probe::new(true);
        assert!(probe
            .build(&[path(b"a")], &[false], Some(&[]), limits)
            .unwrap()
            .is_empty());
        assert_eq!(*probe.events.borrow(), ["reserve", "next"]);
    }
}
