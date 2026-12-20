//! Component-wise restore selection, including required source ancestors.
use vstd::prelude::*;

verus! {

use crate::path::BackupPath;
#[cfg(verus_keep_ghost)]
use crate::path::component_prefix;

pub open spec fn entry_selected_model(root: Seq<Seq<u8>>, path: Seq<Seq<u8>>) -> bool {
    component_prefix(root, path) || component_prefix(path, root)
}

//= docs/parsing-requirements.md#restore-005
//= type=implementation
//# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
pub fn entry_selected(root: &BackupPath, path: &BackupPath) -> (result: bool)
    ensures result == entry_selected_model(root@, path@),
{
    root.is_component_prefix_of(path) || path.is_component_prefix_of(root)
}

/// The first matching position, or the sequence length when no root matches.
pub open spec fn first_selected_root(roots: Seq<BackupPath>, path: Seq<Seq<u8>>) -> int {
    let matches = roots.map_values(|root: BackupPath| entry_selected_model(root@, path));
    match matches.index_of_first(true) {
        Some(index) => index,
        None => roots.len() as int,
    }
}

pub open spec fn scan_roots_for_path_model(
    roots: Seq<BackupPath>,
    path: Seq<Seq<u8>>,
    checks: usize,
    max_checks: usize,
) -> Option<(bool, usize)> {
    let k = first_selected_root(roots, path);
    let consumed = if k < roots.len() { k + 1 } else { roots.len() as int };
    let total = checks as int + consumed;
    // An empty scan performs no charge and therefore no budget check.
    if roots.len() == 0 || (total <= usize::MAX as int && total <= max_checks as int) {
        Some((k < roots.len(), total as usize))
    } else {
        None
    }
}

//= docs/parsing-requirements.md#restore-005
//= type=implementation
//# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
pub fn scan_roots_for_path(
    roots: &[BackupPath],
    path: &BackupPath,
    checks: usize,
    max_checks: usize,
) -> (result: Option<(bool, usize)>)
    ensures result == scan_roots_for_path_model(roots@, path@, checks, max_checks),
{
    let ghost matches = roots@.map_values(|root: BackupPath| entry_selected_model(root@, path@));
    let ghost k = first_selected_root(roots@, path@);
    proof {
        matches.index_of_first_ensures(true);
        assert forall|i: int| 0 <= i < k
            implies !entry_selected_model(roots@[i]@, path@) by {
            assert(matches[i] == entry_selected_model(roots@[i]@, path@));
            assert(!matches[i]);
        }
    }
    let mut index = 0usize;
    let mut next_checks = checks;
    while index < roots.len()
        invariant
            index <= roots.len(),
            next_checks as int == checks as int + index as int,
            index == 0 || next_checks <= max_checks,
            forall|i: int| 0 <= i < index
                ==> !entry_selected_model(roots@[i]@, path@),
            k == first_selected_root(roots@, path@),
            index <= k <= roots.len(),
            k < roots.len() ==> entry_selected_model(roots@[k]@, path@),
            forall|i: int| 0 <= i < k
                ==> !entry_selected_model(roots@[i]@, path@),
        decreases roots.len() - index,
    {
        // Charge before membership, including the root that first matches.
        next_checks = next_checks.checked_add(1)?;
        if next_checks > max_checks {
            return None;
        }
        if entry_selected(&roots[index], path) {
            assert(index == k);
            return Some((true, next_checks));
        }
        index += 1;
    }
    Some((false, next_checks))
}

}

#[cfg(test)]
mod tests {
    use super::{entry_selected, scan_roots_for_path};
    use crate::path::BackupPath;

    fn path(bytes: &[u8]) -> BackupPath {
        BackupPath::parse(bytes, false, 1024, 32).unwrap()
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn entry_selected_includes_equal_path() {
        assert!(entry_selected(&path(b"a/b"), &path(b"a/b")));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn entry_selected_includes_strict_descendant() {
        assert!(entry_selected(&path(b"a/b"), &path(b"a/b/c")));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn entry_selected_includes_strict_ancestor() {
        assert!(entry_selected(&path(b"a/b/c"), &path(b"a/b")));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn entry_selected_excludes_unrelated_paths() {
        assert!(!entry_selected(&path(b"a/b"), &path(b"c/d")));
        assert!(!entry_selected(&path(b"a/b"), &path(b"a/c")));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn entry_selected_excludes_near_prefix_sibling() {
        assert!(!entry_selected(&path(b"a/b"), &path(b"a/bc")));
        assert!(!entry_selected(&path(b"a/bc"), &path(b"a/b")));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn entry_selected_includes_empty_root() {
        assert!(entry_selected(&path(b""), &path(b"a/b")));
        assert!(entry_selected(&path(b"a/b"), &path(b"")));
        assert!(entry_selected(&path(b""), &path(b"")));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn scan_roots_for_path_no_roots() {
        assert_eq!(
            scan_roots_for_path(&[], &path(b"a/b"), 7, 10),
            Some((false, 7))
        );
        assert_eq!(
            scan_roots_for_path(&[], &path(b"a/b"), 0, 0),
            Some((false, 0))
        );
        assert_eq!(
            scan_roots_for_path(&[], &path(b"a/b"), usize::MAX, 0),
            Some((false, usize::MAX))
        );
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn scan_roots_for_path_first_root_match() {
        let roots = [path(b"a"), path(b"a/b"), path(b"c")];
        assert_eq!(
            scan_roots_for_path(&roots, &path(b"a/b"), 7, 8),
            Some((true, 8))
        );
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn scan_roots_for_path_later_root_match() {
        let roots = [path(b"c"), path(b"a/b/c"), path(b"a/b"), path(b"d")];
        assert_eq!(
            scan_roots_for_path(&roots, &path(b"a/b"), 7, 10),
            Some((true, 9))
        );
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn scan_roots_for_path_no_match() {
        let roots = [path(b"c"), path(b"a/c"), path(b"d")];
        assert_eq!(
            scan_roots_for_path(&roots, &path(b"a/b"), 7, 10),
            Some((false, 10))
        );
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn scan_roots_for_path_exact_limit_match() {
        let roots = [path(b"c"), path(b"a/b")];
        assert_eq!(
            scan_roots_for_path(&roots, &path(b"a/b"), 7, 9),
            Some((true, 9))
        );
        assert_eq!(
            scan_roots_for_path(&roots, &path(b"a/b"), usize::MAX - 2, usize::MAX),
            Some((true, usize::MAX))
        );
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn scan_roots_for_path_one_over_limit() {
        let roots = [path(b"c"), path(b"a/b")];
        assert_eq!(scan_roots_for_path(&roots, &path(b"a/b"), 7, 8), None);
        assert_eq!(scan_roots_for_path(&roots, &path(b"c"), 8, 8), None);
        assert_eq!(scan_roots_for_path(&roots, &path(b"d"), 7, 8), None);
        assert_eq!(scan_roots_for_path(&roots, &path(b"c"), 9, 8), None);
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn scan_roots_for_path_near_prefix_sibling() {
        assert_eq!(
            scan_roots_for_path(&[path(b"a/b")], &path(b"a/bc"), 7, 8),
            Some((false, 8))
        );
        assert_eq!(
            scan_roots_for_path(&[path(b"a/bc")], &path(b"a/b"), 7, 8),
            Some((false, 8))
        );
    }

    #[test]
    //= docs/parsing-requirements.md#restore-005
    //= type=test
    //# A restore selection requiring unsupported filesystem entry types MUST fail before publication with an entry-specific diagnostic.
    fn scan_roots_for_path_overflow() {
        let roots = [path(b"c"), path(b"a/b")];
        assert_eq!(
            scan_roots_for_path(&roots, &path(b"a/b"), usize::MAX - 1, usize::MAX),
            None
        );
        assert_eq!(
            scan_roots_for_path(&roots, &path(b"c"), usize::MAX, usize::MAX),
            None
        );
        assert_eq!(
            scan_roots_for_path(&roots, &path(b"c"), usize::MAX - 1, usize::MAX),
            Some((true, usize::MAX))
        );
    }
}
