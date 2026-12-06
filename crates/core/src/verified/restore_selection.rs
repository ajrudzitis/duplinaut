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

}

#[cfg(test)]
mod tests {
    use super::entry_selected;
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
}
