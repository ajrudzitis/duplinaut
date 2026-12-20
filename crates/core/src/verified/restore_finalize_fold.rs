//! Reverse finalization fold and the cursor invariant used by the native loop.
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use super::restore_finalize::finalization_cursor_model;
use super::restore_finalize::{
    advance_finalization_cursor, start_finalization, FinalizationCursor, FinalizationEvent,
};

verus! {

/// Continue with the remaining indices in descending order, then the root.
/// Every transition propagates failure, including either root transition.
pub open spec fn finalize_reverse_from(
    is_directory: Seq<bool>,
    remaining: usize,
    cursor: Option<FinalizationCursor>,
) -> Option<FinalizationCursor>
    decreases remaining,
{
    match cursor {
        None => None,
        Some(current) => {
            if remaining > is_directory.len() {
                None
            } else if remaining == 0 {
                match finalization_cursor_model(current, FinalizationEvent::BeginRoot) {
                    None => None,
                    Some(root) => finalization_cursor_model(root, FinalizationEvent::CommitRoot),
                }
            } else {
                let index = (remaining - 1) as usize;
                let next = if is_directory[index as int] {
                    match finalization_cursor_model(
                        current, FinalizationEvent::BeginDirectory { index },
                    ) {
                        None => None,
                        Some(pending) => finalization_cursor_model(
                            pending, FinalizationEvent::CommitDirectory { index },
                        ),
                    }
                } else {
                    finalization_cursor_model(
                        current, FinalizationEvent::SkipNonDirectory { index },
                    )
                };
                finalize_reverse_from(is_directory, index, next)
            }
        },
    }
}

pub open spec fn finalize_reverse_model(
    node_count: usize,
    is_directory: Seq<bool>,
) -> Option<FinalizationCursor> {
    if is_directory.len() != node_count {
        None
    } else {
        finalize_reverse_from(is_directory, node_count, Some(FinalizationCursor::Nodes {
            next_index: node_count,
            pending_directory: None,
        }))
    }
}

/// At each iteration boundary the cursor's next index is the remaining count.
pub(crate) proof fn finalize_reverse_from_complete(
    is_directory: Seq<bool>,
    remaining: usize,
)
    requires remaining <= is_directory.len(),
    ensures
        finalize_reverse_from(is_directory, remaining, Some(FinalizationCursor::Nodes {
            next_index: remaining,
            pending_directory: None,
        })) == Some(FinalizationCursor::Complete),
    decreases remaining,
{
    if remaining > 0 {
        let index = (remaining - 1) as usize;
        assert(finalize_reverse_from(is_directory, remaining, Some(FinalizationCursor::Nodes {
            next_index: remaining,
            pending_directory: None,
        })) == finalize_reverse_from(is_directory, index, Some(FinalizationCursor::Nodes {
            next_index: index,
            pending_directory: None,
        })));
        finalize_reverse_from_complete(is_directory, index);
    }
}

//= docs/parsing-requirements.md#restore-018
//= type=implementation
//# Directory final modes and mtimes MUST be applied through retained FDs after descendant creation, in reverse ancestor order, with restore-root metadata last.
// The native loop keeps syscalls between begin/commit, so this executable
// reference is exercised by tests; its continuation is connected below.
#[allow(dead_code, reason = "reference fold for the interleaved native loop")]
pub(crate) fn finalize_reverse(
    node_count: usize,
    is_directory: &[bool],
) -> (cursor: Option<FinalizationCursor>)
    ensures
        cursor == finalize_reverse_model(node_count, is_directory@),
        is_directory.len() == node_count ==> cursor == Some(FinalizationCursor::Complete),
        is_directory.len() != node_count ==> cursor == None,
{
    if is_directory.len() != node_count {
        return None;
    }
    let mut current = start_finalization(node_count);
    let mut i = node_count;
    while i > 0
        invariant
            is_directory.len() == node_count,
            i <= node_count,
            current == (FinalizationCursor::Nodes {
                next_index: i,
                pending_directory: None,
            }),
            finalize_reverse_model(node_count, is_directory@)
                == finalize_reverse_from(is_directory@, i, Some(current)),
        decreases i,
    {
        let ghost previous = current;
        let ghost remaining = i;
        i -= 1;
        if is_directory[i] {
            current = advance_finalization_cursor(
                current, FinalizationEvent::BeginDirectory { index: i },
            )?;
            current = advance_finalization_cursor(
                current, FinalizationEvent::CommitDirectory { index: i },
            )?;
        } else {
            current = advance_finalization_cursor(
                current, FinalizationEvent::SkipNonDirectory { index: i },
            )?;
        }
        proof {
            assert(current == (FinalizationCursor::Nodes {
                next_index: i,
                pending_directory: None,
            }));
            assert(finalize_reverse_from(is_directory@, remaining, Some(previous))
                == finalize_reverse_from(is_directory@, i, Some(current)));
        }
    }
    current = advance_finalization_cursor(current, FinalizationEvent::BeginRoot)?;
    advance_finalization_cursor(current, FinalizationEvent::CommitRoot)
}

/// Verified checkpoint for `populate`, which itself remains native Rust.
/// A passing checkpoint identifies the exact cursor at a reverse-loop boundary
/// and equates its remaining continuation with the complete reference fold,
/// for every directory classification of the plan's length. No bitmap needs
/// to be allocated in the native controller. Filesystem effects remain native.
pub(crate) fn finalization_fold_checkpoint(
    node_count: usize,
    remaining: usize,
    cursor: FinalizationCursor,
) -> (matches: bool)
    ensures
        matches == (remaining <= node_count && cursor == (FinalizationCursor::Nodes {
            next_index: remaining,
            pending_directory: None,
        })),
        matches ==> forall|is_directory: Seq<bool>| is_directory.len() == node_count
            ==> finalize_reverse_from(is_directory, remaining, Some(cursor))
                == finalize_reverse_model(node_count, is_directory)
                && finalize_reverse_model(node_count, is_directory)
                    == Some(FinalizationCursor::Complete),
{
    let matches = remaining <= node_count && match cursor {
        FinalizationCursor::Nodes { next_index, pending_directory: None } => {
            next_index == remaining
        },
        _ => false,
    };
    proof {
        if matches {
            assert forall|is_directory: Seq<bool>| is_directory.len() == node_count
                implies finalize_reverse_from(is_directory, remaining, Some(cursor))
                    == finalize_reverse_model(node_count, is_directory)
                    && finalize_reverse_model(node_count, is_directory)
                        == Some(FinalizationCursor::Complete) by {
                finalize_reverse_from_complete(is_directory, remaining);
                finalize_reverse_from_complete(is_directory, node_count);
            }
        }
    }
    matches
}

}

#[cfg(test)]
mod tests {
    use super::{finalization_fold_checkpoint, finalize_reverse, FinalizationCursor};

    #[test]
    //= docs/parsing-requirements.md#restore-018
    //= type=test
    //# Directory final modes and mtimes MUST be applied through retained FDs after descendant creation, in reverse ancestor order, with restore-root metadata last.
    fn finalize_reverse_all_directories() {
        assert_eq!(
            finalize_reverse(3, &[true; 3]),
            Some(FinalizationCursor::Complete)
        );
    }

    #[test]
    //= docs/parsing-requirements.md#restore-018
    //= type=test
    //# Directory final modes and mtimes MUST be applied through retained FDs after descendant creation, in reverse ancestor order, with restore-root metadata last.
    fn finalize_reverse_all_non_directories() {
        assert_eq!(
            finalize_reverse(3, &[false; 3]),
            Some(FinalizationCursor::Complete)
        );
    }

    #[test]
    //= docs/parsing-requirements.md#restore-018
    //= type=test
    //# Directory final modes and mtimes MUST be applied through retained FDs after descendant creation, in reverse ancestor order, with restore-root metadata last.
    fn finalize_reverse_mixed() {
        for flags in [
            &[true, false, true, false][..],
            &[false, true, false, true][..],
        ] {
            assert_eq!(
                finalize_reverse(flags.len(), flags),
                Some(FinalizationCursor::Complete)
            );
        }
    }

    #[test]
    //= docs/parsing-requirements.md#restore-018
    //= type=test
    //# Directory final modes and mtimes MUST be applied through retained FDs after descendant creation, in reverse ancestor order, with restore-root metadata last.
    fn finalize_reverse_empty() {
        assert_eq!(finalize_reverse(0, &[]), Some(FinalizationCursor::Complete));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-018
    //= type=test
    //# Directory final modes and mtimes MUST be applied through retained FDs after descendant creation, in reverse ancestor order, with restore-root metadata last.
    fn finalize_reverse_rejects_length_mismatch() {
        for (count, flags) in [
            (1, &[][..]),
            (0, &[true][..]),
            (3, &[true, false][..]),
            (1, &[false, true][..]),
        ] {
            assert_eq!(finalize_reverse(count, flags), None);
        }
    }

    #[test]
    //= docs/parsing-requirements.md#restore-018
    //= type=test
    //# Directory final modes and mtimes MUST be applied through retained FDs after descendant creation, in reverse ancestor order, with restore-root metadata last.
    fn finalization_fold_checkpoint_requires_exact_iteration_boundary() {
        for remaining in 0..=3 {
            assert!(finalization_fold_checkpoint(
                3,
                remaining,
                FinalizationCursor::Nodes {
                    next_index: remaining,
                    pending_directory: None,
                }
            ));
        }
        for cursor in [
            FinalizationCursor::Nodes {
                next_index: 1,
                pending_directory: None,
            },
            FinalizationCursor::Nodes {
                next_index: 0,
                pending_directory: Some(0),
            },
            FinalizationCursor::RootReady,
            FinalizationCursor::Complete,
        ] {
            assert!(!finalization_fold_checkpoint(3, 0, cursor));
        }
        assert!(!finalization_fold_checkpoint(
            0,
            1,
            FinalizationCursor::Nodes {
                next_index: 1,
                pending_directory: None,
            }
        ));
    }
}
