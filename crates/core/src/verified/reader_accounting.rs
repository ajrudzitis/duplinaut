//! Bounded read-buffer, object-check and normalization-view accounting.
//! These prove local admissions, not the whole reader or total heap use.
use vstd::prelude::*;

verus! {

/// Admit the exact discovered length before opening or reserving a read buffer.
//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
pub fn admit_stored_buffer(
    size: usize,
    buffer_limit: usize,
    object_limit: usize,
) -> (result: Option<usize>)
    ensures result == if size <= buffer_limit && size <= object_limit {
        Some(size)
    } else {
        None
    },
{
    if size <= buffer_limit && size <= object_limit {
        Some(size)
    } else {
        None
    }
}

pub open spec fn normalization_view_admission_model(
    record_count: usize,
    per_entry_bytes: usize,
    limit: usize,
) -> Option<usize> {
    let count = if record_count < 4 { 4int } else { record_count as int };
    let bytes = count * per_entry_bytes as int;
    if bytes <= usize::MAX as int && bytes <= limit as int {
        Some(bytes as usize)
    } else {
        None
    }
}

//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
pub fn normalization_view_admission(
    record_count: usize,
    per_entry_bytes: usize,
    limit: usize,
) -> (result: Option<usize>)
    ensures result == normalization_view_admission_model(record_count, per_entry_bytes, limit),
{
    let count = record_count.max(4);
    let bytes = count.checked_mul(per_entry_bytes)?;
    if bytes <= limit {
        Some(bytes)
    } else {
        None
    }
}

//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
//= docs/parsing-requirements.md#parse-chain-002
//= type=implementation
//# The reader MUST report missing sets, missing required volumes, and ambiguous chain branches without silently treating the resulting snapshot as complete.
pub fn charge_object_check(checked: usize, limit: usize) -> (result: Option<usize>)
    ensures match result {
        Some(next) => checked < limit && next as int == checked as int + 1 && next <= limit,
        None => checked >= limit || checked == usize::MAX,
    },
{
    if checked >= limit {
        None
    } else {
        match checked.checked_add(1) {
            Some(next) if next <= limit => Some(next),
            _ => None,
        }
    }
}
}

#[cfg(test)]
mod tests {
    use super::{admit_stored_buffer, normalization_view_admission};

    #[test]
    fn stored_buffer_admission_checks_both_limits_and_preserves_exact_size() {
        assert_eq!(admit_stored_buffer(64, 64, 64), Some(64));
        assert_eq!(admit_stored_buffer(64, 63, 64), None);
        assert_eq!(admit_stored_buffer(64, 64, 63), None);
        assert_eq!(
            admit_stored_buffer(usize::MAX, usize::MAX, usize::MAX),
            Some(usize::MAX)
        );
    }

    #[test]
    //= docs/parsing-requirements.md#parse-gen-005
    //= type=test
    //# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
    fn normalization_view_admission_clamps_small_record_counts() {
        for record_count in 0..=4 {
            assert_eq!(normalization_view_admission(record_count, 3, 12), Some(12));
        }
    }

    #[test]
    //= docs/parsing-requirements.md#parse-gen-005
    //= type=test
    //# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
    fn normalization_view_admission_accepts_exact_limit() {
        assert_eq!(normalization_view_admission(5, 3, 15), Some(15));
        assert_eq!(
            normalization_view_admission(usize::MAX, 1, usize::MAX),
            Some(usize::MAX)
        );
        assert_eq!(normalization_view_admission(usize::MAX, 0, 0), Some(0));
    }

    #[test]
    //= docs/parsing-requirements.md#parse-gen-005
    //= type=test
    //# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
    fn normalization_view_admission_rejects_one_over_limit() {
        assert_eq!(normalization_view_admission(5, 3, 14), None);
        assert_eq!(normalization_view_admission(0, 3, 11), None);
    }

    #[test]
    //= docs/parsing-requirements.md#parse-gen-005
    //= type=test
    //# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
    fn normalization_view_admission_rejects_multiplication_overflow() {
        assert_eq!(
            normalization_view_admission(usize::MAX, 2, usize::MAX),
            None
        );
        assert_eq!(
            normalization_view_admission(0, usize::MAX, usize::MAX),
            None
        );
    }

    #[test]
    //= docs/parsing-requirements.md#parse-gen-005
    //= type=test
    //# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
    fn normalization_view_admission_charges_production_reference_bytes() {
        let per_entry_bytes = 2 * std::mem::size_of::<&crate::manifest::VolumeRecord>();
        let minimum_bytes = std::mem::size_of::<[&crate::manifest::VolumeRecord; 8]>();
        let five_record_bytes = std::mem::size_of::<[&crate::manifest::VolumeRecord; 10]>();
        assert_eq!(
            normalization_view_admission(0, per_entry_bytes, minimum_bytes),
            Some(minimum_bytes)
        );
        assert_eq!(
            normalization_view_admission(5, per_entry_bytes, five_record_bytes),
            Some(five_record_bytes)
        );
    }
}
