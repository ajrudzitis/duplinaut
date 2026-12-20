//! Checked preflight and byte admission for multipart assembly.
use vstd::prelude::*;

verus! {

/// Return the new retained charge only if it fits with live scratch bytes.
//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
pub fn admit_assembly_bytes(
    used: usize,
    added: usize,
    scratch: usize,
    limit: usize,
) -> (result: Option<usize>)
    ensures result == if used as int + added as int + scratch as int <= limit as int {
        Some((used as int + added as int) as usize)
    } else {
        None
    },
{
    let retained = used.checked_add(added)?;
    let live = retained.checked_add(scratch)?;
    if live <= limit { Some(retained) } else { None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MultipartMetadataReservation {
    pub bytes: usize,
}

pub open spec fn reserve_multipart_metadata_model(
    raw_record_count: usize,
    volume_reference_bytes: usize,
    raw_occurrence_bytes: usize,
    assembler_shell_bytes: usize,
    limit: usize,
) -> Option<MultipartMetadataReservation> {
    let slots = if raw_record_count < 4 { 4int } else { raw_record_count as int };
    let reference_count = slots * 2;
    let reference_bytes = reference_count * volume_reference_bytes as int;
    let occurrence_bytes = slots * raw_occurrence_bytes as int;
    let total = reference_bytes + occurrence_bytes + assembler_shell_bytes as int;
    if reference_count <= usize::MAX as int
        && reference_bytes <= usize::MAX as int
        && occurrence_bytes <= usize::MAX as int
        && total <= usize::MAX as int
        && total <= limit as int
    {
        Some(MultipartMetadataReservation { bytes: total as usize })
    } else {
        None
    }
}

//= docs/parsing-requirements.md#parse-gen-005
//= type=implementation
//# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
pub fn reserve_multipart_metadata(
    raw_record_count: usize,
    volume_reference_bytes: usize,
    raw_occurrence_bytes: usize,
    assembler_shell_bytes: usize,
    limit: usize,
) -> (result: Option<MultipartMetadataReservation>)
    ensures result == reserve_multipart_metadata_model(
        raw_record_count,
        volume_reference_bytes,
        raw_occurrence_bytes,
        assembler_shell_bytes,
        limit,
    ),
{
    let slots = raw_record_count.max(4);
    let reference_count = slots.checked_mul(2)?;
    let reference_bytes = reference_count.checked_mul(volume_reference_bytes)?;
    let occurrence_bytes = slots.checked_mul(raw_occurrence_bytes)?;
    let bytes = reference_bytes
        .checked_add(occurrence_bytes)?
        .checked_add(assembler_shell_bytes)?;
    if bytes > limit {
        return None;
    }
    Some(MultipartMetadataReservation { bytes })
}

}

#[cfg(test)]
mod tests {
    use super::{admit_assembly_bytes, reserve_multipart_metadata, MultipartMetadataReservation};

    #[test]
    fn assembly_byte_admission_checks_exact_live_limit_and_overflow() {
        assert_eq!(admit_assembly_bytes(3, 5, 2, 10), Some(8));
        assert_eq!(admit_assembly_bytes(3, 5, 2, 9), None);
        assert_eq!(admit_assembly_bytes(3, 5, 0, 8), Some(8));
        assert_eq!(admit_assembly_bytes(3, 5, 0, 7), None);
        assert_eq!(admit_assembly_bytes(usize::MAX, 1, 0, usize::MAX), None);
        assert_eq!(admit_assembly_bytes(usize::MAX, 0, 1, usize::MAX), None);
    }

    #[test]
    //= docs/parsing-requirements.md#parse-gen-005
    //= type=test
    //# The reader MUST enforce explicit configurable bounds on decoded bytes, entry counts, path lengths, nesting, metadata storage, reconstructed bytes, and temporary storage.
    fn multipart_metadata_reservation_checks_exact_short_and_overflow() {
        let exact = reserve_multipart_metadata(2, 8, 1, 9, 77);
        assert_eq!(exact, Some(MultipartMetadataReservation { bytes: 77 }));
        assert_eq!(reserve_multipart_metadata(2, 8, 1, 9, 76), None);
        assert_eq!(
            reserve_multipart_metadata(usize::MAX, 1, 1, 0, usize::MAX),
            None
        );
        assert_eq!(
            reserve_multipart_metadata(0, 0, 1, usize::MAX, usize::MAX),
            None
        );
    }
}
