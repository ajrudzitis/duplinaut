//! First matching parent path, offset by the reserved root directory-FD slot.
use vstd::prelude::*;

verus! {

use crate::path::BackupPath;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpec;

pub open spec fn parent_matches_model(
    paths: Seq<Seq<Seq<u8>>>,
    parent: Seq<Seq<u8>>,
) -> Seq<bool> {
    paths.map_values(|path: Seq<Seq<u8>>| path == parent)
}

pub open spec fn restore_parent_index_model(
    paths: Seq<Seq<Seq<u8>>>,
    parent: Seq<Seq<u8>>,
) -> Option<usize> {
    let matches = parent_matches_model(paths, parent);
    match matches.index_of_first(true) {
        Some(index) => Some((index + 1) as usize),
        None => None,
    }
}

//= docs/parsing-requirements.md#restore-012
//= type=implementation
//# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
pub(crate) fn paths_share_components(
    path: &BackupPath,
    parent: &[Vec<u8>],
) -> (result: bool)
    ensures
        result == (path@ == parent@.map_values(|component: Vec<u8>| component@)),
        // In the native loop, all earlier candidates have already compared unequal.
        result ==> forall|paths: Seq<Seq<Seq<u8>>>, examined: int|
            paths.len() <= usize::MAX && 0 <= examined < paths.len()
            && paths[examined] == path@
            && (forall|i: int| 0 <= i < examined
                ==> paths[i] != parent@.map_values(|component: Vec<u8>| component@))
            ==> restore_parent_index_model(
                paths, parent@.map_values(|component: Vec<u8>| component@),
            ) == Some((examined + 1) as usize),
{
    let parts = path.components();
    let candidate = parts.as_slice();
    let result = candidate == parent;
    proof {
        vstd::std_specs::vec::axiom_spec_len(parts);
        let actual = parts@.map_values(|component: Vec<u8>| component@);
        let expected = parent@.map_values(|component: Vec<u8>| component@);
        assert(candidate@ == parts@);
        assert(actual == path@);
        assert(<[Vec<u8>] as PartialEqSpec>::obeys_eq_spec());
        assert(result == candidate.eq_spec(parent));
        if result {
            assert forall|i: int| 0 <= i < actual.len()
                implies actual[i] == expected[i] by {
                assert(candidate@[i].eq_spec(&parent@[i]));
                assert(candidate@[i]@ =~= parent@[i]@);
            }
            assert(actual =~= expected);
        } else if actual == expected {
            assert forall|i: int| 0 <= i < parts.len()
                implies candidate@[i].eq_spec(&parent@[i]) by {
                assert(0 <= i < actual.len());
                assert(0 <= i < expected.len());
                assert(actual[i] == parts@[i]@);
                assert(expected[i] == parent@[i]@);
                assert(actual[i] == expected[i]);
                assert(candidate@[i]@ == parent@[i]@);
            }
        }
        assert(result == (path@ == expected));
        if result {
            assert forall|paths: Seq<Seq<Seq<u8>>>, examined: int|
                paths.len() <= usize::MAX && 0 <= examined < paths.len()
                && paths[examined] == path@
                && (forall|i: int| 0 <= i < examined ==> paths[i] != expected)
                implies restore_parent_index_model(paths, expected)
                    == Some((examined + 1) as usize) by {
                resolve_parent_index(paths, expected, examined);
                assert(restore_parent_index_model(paths, expected)
                    == Some((examined + 1) as usize));
            }
        }
    }
    result
}

/// The native loop maintains that all earlier candidates differ from `parent`.
/// A successful predicate stops at `examined`; a failed one extends that
/// invariant. Reaching the length returns no index. `examined + 1` is also the
/// number of ticks on a match; exhaustion charges exactly `paths.len()` ticks.
/// This lemma connects those loop exits to the first-match model; it does not
/// claim verification of the native controller or cancellation integration.
pub(crate) proof fn resolve_parent_index(
    paths: Seq<Seq<Seq<u8>>>,
    parent: Seq<Seq<u8>>,
    examined: int,
)
    requires
        paths.len() <= usize::MAX,
        0 <= examined <= paths.len(),
        forall|i: int| 0 <= i < examined ==> paths[i] != parent,
    ensures
        examined < paths.len() && paths[examined] == parent
            ==> restore_parent_index_model(paths, parent) == Some((examined + 1) as usize),
        examined == paths.len() ==> restore_parent_index_model(paths, parent) == None,
        examined < paths.len() && paths[examined] != parent
            ==> forall|i: int| 0 <= i < examined + 1 ==> paths[i] != parent,
{
    let matches = parent_matches_model(paths, parent);
    matches.index_of_first_ensures(true);
    assert forall|i: int| 0 <= i < examined implies !matches[i] by {
        assert(paths[i] != parent);
    }
    match matches.index_of_first(true) {
        Some(first) => {
            assert(paths[first] == parent);
            assert(first >= examined);
            if examined < paths.len() && paths[examined] == parent {
                assert(matches[examined]);
                if first > examined {
                    assert(!matches[examined]);
                }
                assert(first == examined);
                assert(restore_parent_index_model(paths, parent)
                    == Some((examined + 1) as usize));
            }
        },
        None => {
            if examined < paths.len() {
                assert(!matches[examined]);
            }
        },
    }
}

/// Slot zero holds the root. Each completed directory step installs its FD in
/// its own slot, and later steps can borrow only the exact earlier slot.
//= docs/parsing-requirements.md#restore-010
//= type=implementation
//# All operations on backup entries MUST use their original byte-valued single path components relative to retained directory FDs, without reopening a directory by a joined path or following a restored symlink.
pub(crate) fn population_parent<T>(
    dirs: &[Option<T>],
    position: usize,
    parent: usize,
) -> (result: Option<&T>)
    ensures
        match result {
            Some(value) => parent < position < dirs@.len()
                && dirs@[parent as int] == Some(*value),
            None => parent < position < dirs@.len() ==> dirs@[parent as int] is None,
        },
{
    if parent >= position || position >= dirs.len() {
        return None;
    }
    match &dirs[parent] {
        Some(value) => Some(value),
        None => None,
    }
}

}

#[cfg(test)]
mod tests {
    use super::paths_share_components;
    use crate::path::BackupPath;

    fn path(bytes: &[u8]) -> BackupPath {
        BackupPath::parse(bytes, false, 1024, 32).unwrap()
    }

    #[test]
    //= docs/parsing-requirements.md#restore-012
    //= type=test
    //# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
    fn parent_components_match_borrowed_prefix() {
        let child = path(b"a/b/c");
        let parts = child.components();
        let parent = &parts[..parts.len() - 1];
        assert!(paths_share_components(&path(b"a/b"), parent));
        assert!(!paths_share_components(&path(b"a"), parent));
        assert!(!paths_share_components(&child, parent));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-012
    //= type=test
    //# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
    fn parent_components_preserve_boundaries_and_bytes() {
        let parent = path(b"a/b");
        assert!(!paths_share_components(&path(b"a/bc"), parent.components()));
        assert!(!paths_share_components(&path(b"ab"), parent.components()));
        let parent = path(b"a/\xff");
        assert!(paths_share_components(
            &path(b"a/\xff"),
            parent.components()
        ));
        assert!(!paths_share_components(
            &path(b"a/\xfe"),
            parent.components()
        ));
        assert!(paths_share_components(&path(b"."), &[]));
        assert!(!paths_share_components(&path(b"a"), &[]));
    }
}
