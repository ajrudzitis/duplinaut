//! Checked metadata-budget admission before restore-plan allocation.
//! Standard allocation/capacity remains trusted; this is not a selection proof.
use vstd::prelude::*;

verus! {

pub open spec fn restore_plan_metadata_admission_model(
    state_len: usize,
    max_entries: usize,
    per_entry_bytes: usize,
    overhead_bytes: usize,
    max_metadata_bytes: usize,
) -> Option<usize> {
    let capacity = if state_len <= max_entries { state_len } else { max_entries };
    let entry_bytes = capacity as int * per_entry_bytes as int;
    let total = entry_bytes + overhead_bytes as int;
    if entry_bytes <= usize::MAX as int
        && total <= usize::MAX as int
        && total <= max_metadata_bytes as int
    {
        Some(total as usize)
    } else {
        None
    }
}

//= docs/parsing-requirements.md#restore-001
//= type=implementation
//# A restoration MUST preserve each selected entry's backup-relative path beneath a destination that did not exist when publication began.
pub fn restore_plan_metadata_admission(
    state_len: usize,
    max_entries: usize,
    per_entry_bytes: usize,
    overhead_bytes: usize,
    max_metadata_bytes: usize,
) -> (result: Option<usize>)
    ensures result == restore_plan_metadata_admission_model(
        state_len, max_entries, per_entry_bytes, overhead_bytes, max_metadata_bytes,
    ),
{
    let capacity = state_len.min(max_entries);
    let bytes = capacity.checked_mul(per_entry_bytes).and_then(
        |b: usize| -> (sum: Option<usize>)
            ensures sum == if b as int + overhead_bytes as int <= usize::MAX as int {
                Some((b as int + overhead_bytes as int) as usize)
            } else {
                None
            },
        {
            b.checked_add(overhead_bytes)
        },
    );
    match bytes {
        Some(bytes) if bytes <= max_metadata_bytes => Some(bytes),
        _ => None,
    }
}

}

#[cfg(test)]
mod tests {
    use super::restore_plan_metadata_admission;
    use crate::restore_plan::{PlannedEntry, RestorePlan};

    #[test]
    //= docs/parsing-requirements.md#restore-001
    //= type=test
    //# A restoration MUST preserve each selected entry's backup-relative path beneath a destination that did not exist when publication began.
    fn restore_plan_metadata_admission_checks_clamp_exact_limit_and_one_over() {
        assert_eq!(restore_plan_metadata_admission(5, 3, 4, 8, 20), Some(20));
        assert_eq!(restore_plan_metadata_admission(3, 5, 4, 8, 20), Some(20));
        assert_eq!(restore_plan_metadata_admission(3, 3, 4, 8, 19), None);
        assert_eq!(restore_plan_metadata_admission(0, 3, 4, 8, 8), Some(8));
        assert_eq!(restore_plan_metadata_admission(3, 0, 4, 8, 8), Some(8));
    }

    #[test]
    //= docs/parsing-requirements.md#restore-001
    //= type=test
    //# A restoration MUST preserve each selected entry's backup-relative path beneath a destination that did not exist when publication began.
    fn restore_plan_metadata_admission_rejects_multiply_and_add_overflow() {
        assert_eq!(
            restore_plan_metadata_admission(usize::MAX, usize::MAX, 2, 0, usize::MAX),
            None
        );
        assert_eq!(
            restore_plan_metadata_admission(1, 1, usize::MAX, 1, usize::MAX),
            None
        );
        assert_eq!(
            restore_plan_metadata_admission(1, 1, usize::MAX, 0, usize::MAX),
            Some(usize::MAX)
        );
    }

    #[test]
    //= docs/parsing-requirements.md#restore-001
    //= type=test
    //# A restoration MUST preserve each selected entry's backup-relative path beneath a destination that did not exist when publication began.
    fn restore_plan_metadata_admission_uses_production_sizes() {
        let per_entry_bytes = std::mem::size_of::<PlannedEntry<'_>>();
        let overhead_bytes = std::mem::size_of::<RestorePlan<'_>>();
        let total = 3 * per_entry_bytes + overhead_bytes;
        assert_eq!(
            restore_plan_metadata_admission(5, 3, per_entry_bytes, overhead_bytes, total),
            Some(total)
        );
        assert_eq!(
            restore_plan_metadata_admission(5, 3, per_entry_bytes, overhead_bytes, total - 1),
            None
        );
    }
}
