//! First matching parent path, offset by the reserved root directory-FD slot.
use vstd::prelude::*;

verus! {

use crate::path::BackupPath;
#[cfg(verus_keep_ghost)]
use crate::path::component_prefix;

pub open spec fn restore_parent_index_model(
    paths: Seq<Seq<Seq<u8>>>,
    parent: Seq<Seq<u8>>,
) -> Option<usize> {
    let matches = paths.map_values(|path: Seq<Seq<u8>>| path == parent);
    match matches.index_of_first(true) {
        Some(index) => Some((index + 1) as usize),
        None => None,
    }
}

//= docs/parsing-requirements.md#restore-012
//= type=implementation
//# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
pub(crate) fn resolve_parent_index(
    paths: &[BackupPath],
    parent: &BackupPath,
) -> (result: Option<usize>)
    ensures result == restore_parent_index_model(paths@.map_values(|p: BackupPath| p@), parent@),
{
    let ghost values = paths@.map_values(|p: BackupPath| p@);
    let ghost matches = values.map_values(|path: Seq<Seq<u8>>| path == parent@);
    let ghost k = match matches.index_of_first(true) {
        Some(index) => index,
        None => paths.len() as int,
    };
    proof {
        matches.index_of_first_ensures(true);
        assert forall|i: int| 0 <= i < k
            implies values[i] != parent@ by {
            assert(matches[i] == (values[i] == parent@));
            assert(!matches[i]);
        }
    }
    let mut index = 0usize;
    while index < paths.len()
        invariant
            values == paths@.map_values(|p: BackupPath| p@),
            index <= paths.len(),
            index <= k <= paths.len(),
            k < paths.len() ==> values[k] == parent@,
            forall|i: int| 0 <= i < k ==> values[i] != parent@,
            restore_parent_index_model(values, parent@)
                == if k < paths.len() { Some((k + 1) as usize) } else { None },
        decreases paths.len() - index,
    {
        let candidate = &paths[index];
        // Mutual component prefixes mean equality, including component boundaries.
        let equal = candidate.is_component_prefix_of(parent)
            && parent.is_component_prefix_of(candidate);
        proof {
            reveal(component_prefix);
            if equal {
                assert(candidate@ =~= parent@);
            } else if candidate@ == parent@ {
                assert(component_prefix(candidate@, parent@));
                assert(component_prefix(parent@, candidate@));
            }
            assert(equal == (values[index as int] == parent@));
        }
        if equal {
            assert(index == k);
            return Some(index + 1);
        }
        index += 1;
    }
    None
}

}

#[cfg(test)]
mod tests {
    use super::resolve_parent_index;
    use crate::path::BackupPath;

    fn path(bytes: &[u8]) -> BackupPath {
        BackupPath::parse(bytes, false, 1024, 32).unwrap()
    }

    #[test]
    //= docs/parsing-requirements.md#restore-012
    //= type=test
    //# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
    fn parent_index_empty_paths() {
        assert_eq!(resolve_parent_index(&[], &path(b"a/b")), None);
    }

    #[test]
    //= docs/parsing-requirements.md#restore-012
    //= type=test
    //# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
    fn parent_index_first_match_at_zero() {
        let paths = [path(b"a/b"), path(b"a/b"), path(b"c")];
        assert_eq!(resolve_parent_index(&paths, &path(b"a/b")), Some(1));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-012
    //= type=test
    //# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
    fn parent_index_first_match_later() {
        let paths = [path(b"a"), path(b"a/b/c"), path(b"a/b"), path(b"a/b")];
        assert_eq!(resolve_parent_index(&paths, &path(b"a/b")), Some(3));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-012
    //= type=test
    //# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
    fn parent_index_no_match() {
        let paths = [path(b"a"), path(b"a/b/c"), path(b"c")];
        assert_eq!(resolve_parent_index(&paths, &path(b"a/b")), None);
    }

    #[test]
    //= docs/parsing-requirements.md#restore-012
    //= type=test
    //# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
    fn parent_index_near_prefix_sibling() {
        assert_eq!(resolve_parent_index(&[path(b"a/b")], &path(b"a/bc")), None);
        assert_eq!(resolve_parent_index(&[path(b"a/bc")], &path(b"a/b")), None);
    }
}
