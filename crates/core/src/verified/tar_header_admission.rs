//! Ordered composition of the proved tar header admission helpers.
//! This contract covers header admission, before payload or extension handling.
use super::tar_entry::{
    admit_header_checksum, admit_tar_header_profile, admit_unsigned_header_fields,
    decode_header_checksum_field, TarHeaderProfile, TarUnsignedHeaderFields,
};
use super::tar_helpers::checksum_matches;
use super::tar_number::{narrow_mode, narrow_mtime, number, unsigned};
use vstd::prelude::*;

verus! {
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TarHeaderAdmissionError {
    Numeric,
    Checksum,
    UnsupportedHeader,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdmittedTarHeader {
    pub expected: u64,
    pub profile: TarHeaderProfile,
    pub mode: u32,
    pub raw_fields: TarUnsignedHeaderFields,
    pub mtime_seconds: i64,
}

/// Each early return fixes the error class before any later admission decision.
/// The numeric models are the existing decoders' models, not new decoders.
pub open spec fn tar_header_admission_model(
    checksum: Seq<u8>, magic_version: Seq<u8>, mode: Seq<u8>, mtime: Seq<u8>,
    size: Seq<u8>, uid: Seq<u8>, gid: Seq<u8>,
    device_major: Seq<u8>, device_minor: Seq<u8>, block: Seq<u8>,
) -> Result<AdmittedTarHeader, TarHeaderAdmissionError>
    recommends block.len() == 512,
{
    match super::tar_number::unsigned_model(checksum) {
        None => Err(TarHeaderAdmissionError::Numeric),
        Some(expected) => {
            if expected != super::tar_helpers::checksum_prefix(block, 512, false)
                && expected != super::tar_helpers::checksum_prefix(block, 512, true) {
                Err(TarHeaderAdmissionError::Checksum)
            } else {
                match super::tar_entry::tar_header_profile_model(magic_version) {
                    None => Err(TarHeaderAdmissionError::UnsupportedHeader),
                    Some(profile) => match super::tar_number::unsigned_model(mode) {
                        None => Err(TarHeaderAdmissionError::Numeric),
                        Some(mode) => if mode > u32::MAX as int {
                            Err(TarHeaderAdmissionError::Numeric)
                        } else {
                            match (
                                super::tar_number::unsigned_model(size),
                                super::tar_number::unsigned_model(uid),
                                super::tar_number::unsigned_model(gid),
                                super::tar_number::unsigned_model(device_major),
                                super::tar_number::unsigned_model(device_minor),
                            ) {
                                (Some(size), Some(uid), Some(gid), Some(major), Some(minor)) => {
                                    match super::tar_number::number_model(mtime) {
                                        None => Err(TarHeaderAdmissionError::Numeric),
                                        Some(mtime) => if i64::MIN as int <= mtime <= i64::MAX as int {
                                            Ok(AdmittedTarHeader {
                                                expected: expected as u64, profile, mode: mode as u32,
                                                raw_fields: TarUnsignedHeaderFields {
                                                    raw_size: size as u64,
                                                    uid: uid as u64, gid: gid as u64,
                                                    device_major: major as u64,
                                                    device_minor: minor as u64,
                                                },
                                                mtime_seconds: mtime as i64,
                                            })
                                        } else { Err(TarHeaderAdmissionError::Numeric) },
                                    }
                                },
                                _ => Err(TarHeaderAdmissionError::Numeric),
                            }
                        },
                    },
                }
            }
        },
    }
}

/// Admit checksum field, checksum, profile, mode, unsigned fields, then mtime.
#[allow(clippy::too_many_arguments)]
pub fn admit_tar_header(
    checksum: &[u8], magic_version: &[u8], mode: &[u8], mtime: &[u8],
    size: &[u8], uid: &[u8], gid: &[u8],
    device_major: &[u8], device_minor: &[u8], block: &[u8],
) -> (result: Result<AdmittedTarHeader, TarHeaderAdmissionError>)
    requires block.len() == 512,
    ensures result == tar_header_admission_model(
        checksum@, magic_version@, mode@, mtime@, size@, uid@, gid@,
        device_major@, device_minor@, block@,
    ),
{
    //= docs/parsing-requirements.md#parse-tar-028
    //# Before comparing a tar header checksum or interpreting magic/version and other numeric header fields, the parser MUST decode the checksum field using the numeric profile in PARSE-TAR-026 as a nonnegative `u64`. If the checksum field is malformed, negative, or outside that range, the parser MUST return Numeric. A successfully decoded checksum that does not match the header MUST continue to return Checksum as specified by PARSE-TAR-024.
    let expected = match decode_header_checksum_field(checksum) {
        Some(value) => value,
        None => return Err(TarHeaderAdmissionError::Numeric),
    };
    //= docs/parsing-requirements.md#parse-tar-024
    //# After decoding the checksum field, the parser MUST reject a header whose checksum does not match before interpreting magic/version or any other numeric header field; that mismatch MUST produce Checksum.
    if !admit_header_checksum(checksum_matches(block, expected)) {
        return Err(TarHeaderAdmissionError::Checksum);
    }
    //= docs/parsing-requirements.md#parse-tar-025
    //# After checksum admission, the parser MUST accept a header only when its eight magic/version bytes are exactly POSIX ustar (`ustar\0` followed by `00`), old GNU (`ustar ` followed by ` \0`), or eight zero bytes for V7. Any other magic/version byte sequence MUST produce UnsupportedHeader. Only POSIX ustar headers may interpret bytes 345 through 499 as a path prefix; old GNU and V7 headers MUST NOT use those bytes as a prefix.
    let profile = match admit_tar_header_profile(magic_version) {
        Some(profile) => profile,
        None => return Err(TarHeaderAdmissionError::UnsupportedHeader),
    };
    //= docs/parsing-requirements.md#parse-tar-011
    //# Tar header mode MUST fit in `u32`, and header mtime MUST fit in `i64`; out-of-range values MUST be rejected as Numeric.
    let mode = match unsigned(mode) {
        Some(value) => match narrow_mode(value) {
            Some(mode) => mode,
            None => return Err(TarHeaderAdmissionError::Numeric),
        },
        None => return Err(TarHeaderAdmissionError::Numeric),
    };
    //= docs/parsing-requirements.md#parse-tar-027
    //# After checksum and header-profile admission, the parser MUST admit raw tar `size`, `uid`, `gid`, `device_major`, and `device_minor` fields as nonnegative `u64` values. A negative decoded value or a value greater than `u64::MAX` MUST produce Numeric before payload-extent selection or output-metadata retention. This raw-field admission MUST still occur when an effective PAX `size` supplies a real entry's payload extent; GNU/PAX extension payload extents continue to use their raw header size as specified by PARSE-TAR-007.
    let raw_fields = match admit_unsigned_header_fields(size, uid, gid, device_major, device_minor) {
        Some(fields) => fields,
        None => return Err(TarHeaderAdmissionError::Numeric),
    };
    //= docs/parsing-requirements.md#parse-tar-011
    //# Tar header mode MUST fit in `u32`, and header mtime MUST fit in `i64`; out-of-range values MUST be rejected as Numeric.
    //= docs/parsing-requirements.md#parse-tar-046
    //# After checksum and header-profile admission, the parser MUST decode and admit the raw tar header `mtime` as a signed `i64` even when an effective PAX `mtime` supplies the real entry's output timestamp. A malformed raw numeric field or a decoded value outside the `i64` range MUST produce Numeric; a valid PAX override MUST NOT mask that raw-header error. This requirement does not change which timestamp is selected for output under PARSE-TAR-029.
    let mtime_seconds = match number(mtime) {
        Some(value) => match narrow_mtime(value) {
            Some(mtime) => mtime,
            None => return Err(TarHeaderAdmissionError::Numeric),
        },
        None => return Err(TarHeaderAdmissionError::Numeric),
    };
    Ok(AdmittedTarHeader { expected, profile, mode, raw_fields, mtime_seconds })
}
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNSIGNED_FIELDS: [(usize, usize); 5] =
        [(124, 136), (108, 116), (116, 124), (329, 337), (337, 345)];

    fn seal(block: &mut [u8; 512]) -> u64 {
        block[148..156].fill(b' ');
        let expected = block.iter().map(|&byte| u64::from(byte)).sum();
        block[148..156].copy_from_slice(format!("{expected:06o}\0 ").as_bytes());
        expected
    }

    fn header() -> [u8; 512] {
        let mut block = [0; 512];
        block[100..108].copy_from_slice(b"0000755\0");
        block[108..116].copy_from_slice(b"0000017\0");
        block[116..124].copy_from_slice(b"0000020\0");
        block[124..136].copy_from_slice(b"00000000021\0");
        block[136..148].fill(0xff); // Reviewed GNU base-256 -1.
        block[257..265].copy_from_slice(b"ustar\x0000");
        block[329..337].copy_from_slice(b"0000022\0");
        block[337..345].copy_from_slice(b"0000023\0");
        seal(&mut block);
        block
    }

    fn run_header(block: &[u8; 512]) -> Result<AdmittedTarHeader, TarHeaderAdmissionError> {
        admit_tar_header(
            &block[148..156],
            &block[257..265],
            &block[100..108],
            &block[136..148],
            &block[124..136],
            &block[108..116],
            &block[116..124],
            &block[329..337],
            &block[337..345],
            block,
        )
    }

    //= docs/parsing-requirements.md#parse-tar-028
    //= type=test
    //# Before comparing a tar header checksum or interpreting magic/version and other numeric header fields, the parser MUST decode the checksum field using the numeric profile in PARSE-TAR-026 as a nonnegative `u64`. If the checksum field is malformed, negative, or outside that range, the parser MUST return Numeric. A successfully decoded checksum that does not match the header MUST continue to return Checksum as specified by PARSE-TAR-024.
    #[test]
    fn checksum_field_numeric_precedes_checksum_mismatch() {
        // Public-parser regression: invalid_checksum_field_precedes_checksum_comparison_and_header_interpretation.
        for checksum in [*b"00000008", [0xff; 8]] {
            let mut block = header();
            block[148..156].copy_from_slice(&checksum);
            block[257..265].copy_from_slice(b"badmagic");
            block[100..108].fill(b'8');
            block[124..136].fill(b'8');
            block[136..148].fill(b'8');
            assert_eq!(decode_header_checksum_field(&checksum), None);
            assert_eq!(run_header(&block), Err(TarHeaderAdmissionError::Numeric));
            block[148..156].copy_from_slice(b"0000000\0");
            assert_eq!(run_header(&block), Err(TarHeaderAdmissionError::Checksum));
        }
    }

    //= docs/parsing-requirements.md#parse-tar-024
    //= type=test
    //# After decoding the checksum field, the parser MUST reject a header whose checksum does not match before interpreting magic/version or any other numeric header field; that mismatch MUST produce Checksum.
    #[test]
    fn checksum_mismatch_precedes_header_profile() {
        // Public-parser regression: checksum_mismatch_precedes_unsupported_magic_and_malformed_numeric_fields.
        let mut block = header();
        block[257..265].copy_from_slice(b"badmagic");
        block[100..108].fill(b'8');
        block[124..136].fill(b'8');
        block[136..148].fill(b'8');
        block[148..156].copy_from_slice(b"0000000\0");
        assert_eq!(run_header(&block), Err(TarHeaderAdmissionError::Checksum));
        seal(&mut block);
        assert_eq!(
            run_header(&block),
            Err(TarHeaderAdmissionError::UnsupportedHeader)
        );
    }

    //= docs/parsing-requirements.md#parse-tar-025
    //= type=test
    //# After checksum admission, the parser MUST accept a header only when its eight magic/version bytes are exactly POSIX ustar (`ustar\0` followed by `00`), old GNU (`ustar ` followed by ` \0`), or eight zero bytes for V7. Any other magic/version byte sequence MUST produce UnsupportedHeader. Only POSIX ustar headers may interpret bytes 345 through 499 as a path prefix; old GNU and V7 headers MUST NOT use those bytes as a prefix.
    #[test]
    fn header_profile_precedes_mode_numeric() {
        let mut block = header();
        block[257..265].copy_from_slice(b"badmagic");
        block[100..108].fill(b'8');
        seal(&mut block);
        assert_eq!(
            run_header(&block),
            Err(TarHeaderAdmissionError::UnsupportedHeader)
        );
        block[257..265].copy_from_slice(b"ustar\x0000");
        seal(&mut block);
        assert_eq!(run_header(&block), Err(TarHeaderAdmissionError::Numeric));
        block[100..108].copy_from_slice(b"0000755\0");
        seal(&mut block);
        assert!(run_header(&block).is_ok());
    }

    //= docs/parsing-requirements.md#parse-tar-011
    //= type=test
    //# Tar header mode MUST fit in `u32`, and header mtime MUST fit in `i64`; out-of-range values MUST be rejected as Numeric.
    #[test]
    fn mode_numeric_precedes_unsigned_fields_numeric() {
        // Both failures map to Numeric; the model proves their relative order.
        // Repair each field in order to exercise both rejection paths and recovery.
        for mode in [*b"00000008", [0xff; 8], [0x80, 0, 0, 1, 0, 0, 0, 0]] {
            let mut block = header();
            block[100..108].copy_from_slice(&mode);
            block[124..136].fill(b'8');
            seal(&mut block);
            assert!(unsigned(&mode).and_then(narrow_mode).is_none());
            assert_eq!(run_header(&block), Err(TarHeaderAdmissionError::Numeric));
            block[124..136].copy_from_slice(b"00000000021\0");
            seal(&mut block);
            assert_eq!(run_header(&block), Err(TarHeaderAdmissionError::Numeric));
            block[100..108].copy_from_slice(b"0000755\0");
            seal(&mut block);
            assert!(run_header(&block).is_ok());
        }
    }

    //= docs/parsing-requirements.md#parse-tar-027
    //= type=test
    //# After checksum and header-profile admission, the parser MUST admit raw tar `size`, `uid`, `gid`, `device_major`, and `device_minor` fields as nonnegative `u64` values. A negative decoded value or a value greater than `u64::MAX` MUST produce Numeric before payload-extent selection or output-metadata retention. This raw-field admission MUST still occur when an effective PAX `size` supplies a real entry's payload extent; GNU/PAX extension payload extents continue to use their raw header size as specified by PARSE-TAR-007.
    //= docs/parsing-requirements.md#parse-tar-046
    //= type=test
    //# After checksum and header-profile admission, the parser MUST decode and admit the raw tar header `mtime` as a signed `i64` even when an effective PAX `mtime` supplies the real entry's output timestamp. A malformed raw numeric field or a decoded value outside the `i64` range MUST produce Numeric; a valid PAX override MUST NOT mask that raw-header error. This requirement does not change which timestamp is selected for output under PARSE-TAR-029.
    #[test]
    fn unsigned_fields_numeric_precedes_mtime_numeric() {
        // Public-parser mtime regression: raw_header_mtime_must_be_admitted_under_valid_pax_override.
        // Same-class precedence is specified by the model; exercise every raw
        // field paired with both mtime decode and narrowing failures.
        for (start, end) in UNSIGNED_FIELDS {
            for invalid in [b'8', 0xff] {
                for mtime in [
                    *b"000000000008",
                    [0x80, 0, 0, 0, 0x80, 0, 0, 0, 0, 0, 0, 0], // i64::MAX + 1
                    [
                        0xff, 0xff, 0xff, 0xff, 0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
                    ],
                ] {
                    let valid = header();
                    let mut block = valid;
                    block[start..end].fill(invalid);
                    block[136..148].copy_from_slice(&mtime);
                    seal(&mut block);
                    assert_eq!(unsigned(&block[start..end]), None);
                    assert!(number(&mtime).and_then(narrow_mtime).is_none());
                    assert_eq!(run_header(&block), Err(TarHeaderAdmissionError::Numeric));
                    block[start..end].copy_from_slice(&valid[start..end]);
                    seal(&mut block);
                    assert_eq!(run_header(&block), Err(TarHeaderAdmissionError::Numeric));
                    block[136..148].copy_from_slice(&valid[136..148]);
                    seal(&mut block);
                    assert!(run_header(&block).is_ok());
                }
            }
        }
        let mut block = header();
        block[124..136].copy_from_slice(&[0x80, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]); // u64::MAX + 1
        seal(&mut block);
        assert_eq!(run_header(&block), Err(TarHeaderAdmissionError::Numeric));
    }

    //= docs/parsing-requirements.md#parse-tar-024
    //= type=test
    //# After decoding the checksum field, the parser MUST reject a header whose checksum does not match before interpreting magic/version or any other numeric header field; that mismatch MUST produce Checksum.
    #[test]
    fn header_admission_success_preserves_all_values_and_profiles() {
        // Public-parser checksum regression: tar_checksum_admission_accepts_unsigned_signed_and_rejects_mismatch.
        for (magic, profile) in [
            (*b"ustar\x0000", TarHeaderProfile::PosixUstar),
            (*b"ustar  \0", TarHeaderProfile::Gnu),
            ([0; 8], TarHeaderProfile::V7),
        ] {
            let mut block = header();
            block[257..265].copy_from_slice(&magic);
            let expected = seal(&mut block);
            assert_eq!(
                run_header(&block),
                Ok(AdmittedTarHeader {
                    expected,
                    profile,
                    mode: 0o755,
                    raw_fields: TarUnsignedHeaderFields {
                        raw_size: 17,
                        uid: 15,
                        gid: 16,
                        device_major: 18,
                        device_minor: 19,
                    },
                    mtime_seconds: -1,
                })
            );
            // Independently construct the alternative signed-byte checksum.
            block[148..156].fill(b' ');
            let signed: i64 = block.iter().map(|&byte| i64::from(byte as i8)).sum();
            assert!(signed >= 0);
            block[148..156].copy_from_slice(format!("{signed:06o}\0 ").as_bytes());
            let admitted = run_header(&block).unwrap();
            assert_eq!(admitted.expected, signed as u64);
            assert_eq!(admitted.profile, profile);
            assert_eq!(admitted.mtime_seconds, -1);
        }
    }
}
