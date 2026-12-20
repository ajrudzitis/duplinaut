# Parser and chain-planning assurance plan

This obligation plan and closeout cover the bounded composition work for
issue #6 (workstream 5). The tables bind each release-critical parser and
chain-planning requirement to its production symbols, an independent semantic
model, the existing accepted proof, the named native regression(s), and any
external assumption. [Issue #6](https://github.com/ajrudzitis/duplinaut/issues/6)

The public filename proof and tar header admission passed Linux x86_64
assurance for PR head `369852b3521a6431ad792b9471db6067c368f7bc`, both on
the PR merge revision and on the branch push. The bounded tar follow-up adds a
locally verified native regression at the `TarVolume::parse` boundary. Duvet
Pages publication follows the merge and successful assurance on `main`.
[PR #10 Linux assurance run 47755644210](https://github.com/ajrudzitis/duplinaut/actions/runs/47755644210/job/146418240816),
[branch-push run 47755637137](https://github.com/ajrudzitis/duplinaut/actions/runs/47755637137)

The requirement IDs, proof module names, milestone names, test names, and file
paths below are real and taken from `docs/parsing-requirements.md`,
`docs/assurance.toml`, `docs/milestone-history.md`, `docs/chain-planning.md`, and
the current `crates/core/src` sources.

## 1. Scope and release grammar boundary

The plan covers three project-owned composition surfaces and nothing wider:

1. **Filename composition** — the public `parse_name` result connected to the
   adopted long/short full/incremental manifest/volume/signature grammar,
   timestamp/suffix handling, and configured name prefixes.
2. **Tar header composition** — checksum admission, magic/version profile,
   numeric narrowing, entry-type and payload extent/termination decisions
   connected to the adopted header semantics.
3. **Chain/descriptor bridge** — a successful metadata chain preserving original
   completed descriptor identity, exact anchor/target, unique forward-contiguous
   selection, and declared limits through the public selected-set adapter.

The release grammar is finite and bounded to exactly:

- Six object kinds (`ObjectKind`: `FullVolume`, `IncrementalVolume`,
  `FullManifest`, `IncrementalManifest`, `FullSignatures`,
  `IncrementalSignatures`) × two name profiles (short, long).
- Four envelope states (`Envelope`: `Plain`, `Gzip`, `OpenPgp`, `Pkcs7`) plus a
  partial bit; short trailer tokens `p`/`z`/`g`, long suffix tokens
  `part`/`gz`/`gpg`/`p7m`.
- Canonical UTC (`YYYYMMDDTHHMMSSZ`) and legacy explicit-zone
  (`YYYY-MM-DDTHH:MM:SSZ` / `±HH:MM`) long timestamps with the configured
  single-byte separator; short base36 timestamps and volumes.
- Three tar magic/version profiles (POSIX `ustar\0`+`00`, old GNU
  `ustar `+` \0`, V7 eight-zero) and the seven ordinary type flags (`0`/NUL
  regular, `1` hardlink, `2` symlink, `3` char, `4` block, `5` dir, `6` FIFO).
- Eleven supported PAX keys (`path`, `linkpath`, `size`, `mtime`, `uid`, `gid`,
  `uname`, `gname`, `atime`, `ctime`, `hdrcharset`).
- The three envelope termination profiles (`Termination::Data`,
  `Termination::Signatures`, `Termination::Encrypted`).

The complete `parse_name` raw-grammar iff, including malformed-input and
outer-scanner completeness, is proved under the `names` gate
([F-1 acceptance](name-raw-grammar-iff-acceptance.md)). Issue #6 requires this
public filename composition with exact input-to-result error routing. Out of
scope for this plan (deferred non-release claims, §4): the whole
`TarVolume::parse` controller call-order/error-precedence refinement, the opaque
`impl Iterator` adapters, allocation/allocator internals, and Rust/Vest
standard-library internals. This is not "every producer/profile"; it is the
adopted release grammar only.

## 2. Status legend

| Mark | Meaning |
| --- | --- |
| `proved` | Independently reviewed Verus contract/refinement proof accepted, and the named native regression passes. Hosted Linux and Pages evidence are recorded by source revision. |
| `proved·local` | Verus proof, native tests, and independent review pass locally; hosted Linux assurance / Duvet Pages still pending (milestone `gate = false` or an `[ ]` history entry). |
| `native` | Named native regression(s) pass; no Verus proof is claimed for this row. |
| `unproved` | In-scope requirement under #6; obligation and required evidence are named below, but the proof/regression has not been earned yet (later-stage work). |
| `deferred` | Release claim explicitly deferred with a named follow-up; not silently trusted. |
| `trusted` | Trusted external boundary (Vest/Rust frontend, Rust std slice/map iterator internals, allocator/allocation). |

## 3. Obligation tables

### 3.1 Filename composition — `parse_name` (`crates/core/src/names.rs`, `crates/core/src/name_dispatch.rs`)

Public surface: `parse_name(input: &[u8], config: NameConfig<'_>) -> Result<Option<ObjectName>, NameError>`,
with `ObjectName { kind, start, end, volume, envelope, partial, short }` and
`NameError { Configuration, Limit, Malformed, Ambiguous }`. `parse_name` runs
`validate_name_preflight` (PARSE-NAME-009 → PARSE-NAME-008) then the
post-preflight controller, whose contract (`parse_name_after_preflight` /
`parse_name_grammar_model`) folds the twelve-table candidate results
through `merge_name_candidate` and `finalize_name_classification`. The public
contract equates the result with this total model, including preflight errors.

| Requirement | Production symbol(s) | Independent semantic model | Existing proof reused | Native regression(s) | External assumption | Status |
| --- | --- | --- | --- | --- | --- | --- |
| PARSE-NAME-001 (kind classification) | `parse_name`, `name_candidate_table`, `stem`, `stem_remainder` | `name_candidate_table_model` (ordered 12 `(kind, short)` pairs); long/short stem tables in `parsing-requirements.md` | `name-candidate-table`, `name-stem-selection`, `name-stem-remainder` (contract) | `names::tests::name_candidate_table_covers_each_kind_profile_once_in_order`, `names::tests::object_kind_stems_match_the_exact_long_and_short_tables`, `names::tests::stem_remainder_matches_exact_prefix_and_returns_borrowed_tail`, `near_miss_object_stems_remain_unrecognized` | none | `proved` |
| PARSE-NAME-001 (trailer/suffix/envelope/partial) | `decode_short_trailer`, `decode_long_trailer_suffix` | `short_trailer_model`, `long_trailer_suffix_model` (kind-specific trailer bytes + suffix token table) | `name-short-trailer`, `name-long-trailer` (contract) | `names::tests::short_trailer_policy_systematically_checks_kinds_tokens_and_extra_fields`, `names::tests::long_trailer_policy_systematically_checks_kinds_suffixes_and_extra_fields`, `short_trailer_suffixes_classify_kind_envelope_and_partial_status`, `long_trailer_suffixes_classify_every_kind_and_reject_extra_fields` | none | `proved` |
| PARSE-NAME-001 (candidate accumulation + ambiguity guard) | `merge_name_candidate` | `name_candidate_merge_model` (left fold; equal results merge, distinct results → `Ambiguous`) | `name-candidate-accumulation` (contract) | `names::tests::name_candidate_accumulator_preserves_none_and_equal_results_and_rejects_conflicts`, `successful_name_survives_a_malformed_overlapping_kind_stem` | none | `proved` |
| PARSE-NAME-001 (final classification: unrelated / recognized-malformed / valid) | `finalize_name_classification` | `name_finalization_model` (`Some` → `Ok`, `None`+recognized → `Malformed`, else `Ok(None)`) | `name-final-classification` (contract) | `names::tests::name_finalizer_covers_candidate_recognition_state_matrix`, `parse_name_finalizes_unrelated_malformed_and_valid_candidates` | none | `proved` |
| PARSE-NAME-001 (per-route body field composition → exact `ObjectName`, all 12 routes) | `body` (12 route arms), `select_body_route`, `body_route_partition` | `selected_body_route_model`, `body_route_count_model` (exact-one-route partition); per-route raw-body models (`*_model` spec fns) | reverse-success `parse_name` refinements: short `FullVolume`/`FullManifest`/`FullSignatures`/`IncrementalManifest`/`IncrementalSignatures` accepted (hosted runs 42206417102, 42212428925, 42216748228, 42222073830, 42226579773) | `name-short-full-volume-reverse-success-acceptance.md`, `name-short-full-manifest-reverse-success-acceptance.md`, `name-short-full-signatures-reverse-success-acceptance.md`, `name-short-incremental-manifest-reverse-success-acceptance.md`, `name-short-incremental-signatures-reverse-success-acceptance.md`; 24/18-case raw-body matrices | none | `proved` (5 short routes) / `proved·local` (short IncrementalVolume + 6 long routes: FullManifest, FullSignatures, IncrementalManifest, IncrementalSignatures, IncrementalVolume, FullVolume) |
| PARSE-NAME-001 (complete raw-grammar iff, malformed-input completeness, outer scanner) | `parse_name`, `parse_name_after_preflight`, `body`, `name_candidate_remainders` | total `parse_name_grammar_model`; `name_body_grammar_model` over the existing twelve raw-body models | `names` (`name-raw-grammar-iff`, `name-raw-grammar-after-preflight`, `name-body-grammar-iff`, `lemma_name_body_grammar_candidate`) | `public_parse_name_raw_grammar_rejects_truncations_and_invalid_body_bytes`, `public_parse_name_matches_all_configured_prefix_rows`, `public_parse_name_malformed_routing_matrix`, `every_official_archive_basename_is_classified`, `parse_name_finalizes_unrelated_malformed_and_valid_candidates` | none | `proved` |
| PARSE-NAME-002 (configured prefix literal order + kind routing) | `parse_name`, `configured_prefix_remainder`, `kind_specific_prefix` | ordered literal global→kind prefix slicing; archive/manifest/signature prefix family per kind, including non-UTF-8 bytes | `name-raw-grammar-prefixes`, `name-prefix-order`, `name-kind-prefix-routing` (contracts) | `public_parse_name_matches_all_configured_prefix_rows`, `public_parse_name_rejects_one_byte_global_and_kind_prefix_near_misses`, `public_parse_name_accepts_non_utf8_configured_prefixes`, `public_parse_name_rejects_non_utf8_prefix_near_misses`, `configured_name_prefixes_are_consumed_global_then_kind_specific`, `each_object_kind_uses_its_configured_prefix_family` | none | `proved` |
| PARSE-NAME-003 (short base36 timestamp + volume) | `decode_base36`, `decode_short_timestamp`, `decode_short_volume_number`, `decode_short_interval` | `base36_digit_model` / `base36_value_model` (nonempty `0-9a-z`, `u64` overflow rejection) | `name-base36-decoder`, `name-short-timestamp`, `name-short-volume` (contract) | `names::tests::base36_decoder_matches_single_and_double_digit_values`, `names::tests::base36_decoder_rejects_empty_invalid_and_overflowing_inputs`, `names::tests::short_timestamp_decodes_base36_epoch_seconds_exactly`, `names::tests::short_timestamp_rejects_empty_invalid_and_overflowing_values`, `names::tests::short_volume_number_exhaustively_decodes_one_and_two_digits`, `names::tests::short_volume_number_rejects_empty_zero_invalid_and_overflow`, `base36_overflow_and_increment_order` | none | `proved` |
| PARSE-NAME-004 (canonical long timestamp) | `parse_long_timestamp`, `clock_fields_valid`, `calendar_date_valid`, `calendar_day_valid`, `calendar_fields_to_unix_seconds`, `days_before_year`, `month_length`, `long_timestamp_framing_valid`, `long_timestamp_field_bounds`, `decode_long_timestamp_numeric_field`, `compose_timestamp_fields` | Gregorian calendar + UTC seconds models; year-offset constant (1901→1970 = 25,202 days) | `name-clock-field-policy`, `name-calendar-field-timestamp-conversion`, `name-unix-epoch-year-offset`, `name-timestamp-framing`, `name-timestamp-field-slices`, `name-timestamp-component-composition`, `name-long-timestamp-refinement`, `name-calendar-date-policy`, `name-calendar-day-policy`, `name-decimal-decoder` (contract + lemma) | `names::tests::clock_field_policy_matches_every_byte_and_boundary`, `names::tests::calendar_fields_convert_to_exact_unix_seconds`, `names::tests::unix_epoch_year_offset_matches_gregorian_boundaries`, `names::tests::timestamp_framing_checks_all_supported_lengths_and_delimiters`, `names::tests::timestamp_numeric_fields_use_exact_format_slices`, `names::tests::validated_timestamp_components_compose_exact_utc_seconds`, `names::tests::calendar_date_policy_rejects_out_of_profile_fields`, `names::tests::calendar_day_predicate_matches_gregorian_month_boundaries`, `every_supported_calendar_day_is_contiguous`, `gregorian_dates_and_zones_are_exact`, `month_lengths_follow_gregorian_leap_year_rules` | none | `proved` |
| PARSE-NAME-005 (partial exclusion) | `ObjectName::completed` | `completed == !partial && envelope != Pkcs7` | `name-completed-artifact-policy` (contract) | `names::tests::completed_artifact_policy_excludes_partial_and_unsupported_objects`, `exact_names_suffixes_prefixes_and_limits` | none | `proved` |
| PARSE-NAME-006 (strict incremental interval) | `decode_short_interval`, `decode_long_interval`, `valid_set_interval` | `valid_set_interval_model` (`end > start` for incremental) | `name-short-interval`, `name-long-interval`, `name-incremental-interval-policy` (contract) | `names::tests::short_interval_decoder_couples_kind_timestamp_and_order_policy`, `names::tests::long_interval_decoder_couples_kind_marker_timestamp_and_order_policy`, `names::tests::set_interval_policy_checks_incremental_order_at_i128_boundaries`, `short_name_intervals_follow_full_and_incremental_kind_policy`, `long_name_intervals_follow_all_kind_and_timestamp_profiles` | none | `proved` |
| PARSE-NAME-007 (legacy explicit-zone + separator) | `decode_zone_offset_token`, `time_separator_valid`, `zone_offset_seconds`, `compose_timestamp_fields` | `zone token` shape/decimal/bounds; separator byte predicate `0x21..0x7e` minus `/ . + -` digits `T t Z z` | `name-zone-token-decoder`, `name-time-separator-policy`, `name-calendar-field-zone-adjustment`, `name-timestamp-framing-legacy` (contract) | `names::tests::zone_token_decoder_checks_every_byte_position_and_boundary`, `names::tests::time_separator_predicate_matches_the_policy_for_every_byte`, `names::tests::invalid_time_separator_is_a_configuration_error`, `explicit_zone_offset_boundaries_are_exact`, `explicit_zone_offset_uses_the_configured_separator` | none | `proved` |
| PARSE-NAME-008 (basename preflight: size limit before NUL/slash) | `validate_name_basename` | size-limit-then-byte precedence over basename contents | `name-basename-preflight` (contract) | `parse_name_preflight_checks_size_before_basename_bytes` | none | `proved` |
| PARSE-NAME-009 (configuration preflight precedence) | `configured_name_prefix_valid`, `name_configuration_valid`, `validate_name_preflight` | config validity (separator in set; no NUL// in prefixes) before basename errors | `name-configuration-preflight` (contract) | `parse_name_rejects_invalid_configuration_before_basename_errors` | none | `proved` |
| PARSE-NAME-010 (body error domain) | `body` (12 routes) | body errors restricted to `Malformed`, plus `Configuration` only for invalid separator | `name-body-grammar-iff` and per-route body error-domain refinements | direct body tests across all 12 routes; `public_parse_name_malformed_routing_matrix` exercises the related PARSE-NAME-001 public routing | none | `proved` |
| PARSE-GEN-002 (consumed range ⊆ input) | `split_dot_field`, `take_dot_field` | `dot_field_boundary_model` / `body_field_split_model` (borrowed subranges of `input`) | `split_dot_field`/`take_dot_field` contracts (inline in `names.rs`) | `truncated_and_byte_invalid_framing_is_rejected` | none | `proved` |
| PARSE-GEN-003 (checked arithmetic before use) | `decode_base36`, `decode_decimal`, `decode_long_volume_number` | `base36_value_model`, decimal `u64` fold, `i128` interval comparison | `name-base36-decoder`, `name-decimal-decoder`, `name-long-volume-bounds` | `names::tests::decimal_decoder_rejects_empty_invalid_and_overflowing_inputs`, `names::tests::long_volume_number_rejects_bad_prefix_zero_invalid_and_overflow`, `long_volume_fields_require_positive_decimal_after_exact_vol_prefix` | none | `proved` |

### 3.2 Tar header composition — `TarVolume::parse` (`crates/core/src/tar.rs`)

Public surface: `TarVolume::parse(bytes: &[u8], profile: Termination, limits: TarLimits) -> Result<TarVolume, TarError>`,
with `TarVolume { entries, entry_stream_bytes }`, `TarEntry` (name, linkname,
entry_type, mode, uid, gid, mtime, uname, gname, atime, ctime, device_major,
device_minor, payload), and `TarError { Limit, Truncated, Checksum, Numeric,
UnsupportedHeader, UnsupportedEntry, UnsupportedPax, Pax, TextEncoding,
DanglingOverride, Termination, Operation, Path }`.

| Requirement | Production symbol(s) | Independent semantic model | Existing proof reused | Native regression(s) | External assumption | Status |
| --- | --- | --- | --- | --- | --- | --- |
| PARSE-TAR-024, PARSE-TAR-028 (checksum admission before profile and other numeric fields) | `TarVolume::parse` → `admit_tar_header` → `decode_header_checksum_field`, `admit_header_checksum` | nonnegative `u64` checksum field first, then compare the unsigned and signed header sums with checksum bytes treated as spaces | `tar-header-admission-composition`, `tar-checksum-field-decode`, `tar-header-checksum-precedence` | `invalid_checksum_field_precedes_checksum_comparison_and_header_interpretation`, `checksum_mismatch_precedes_unsupported_magic_and_malformed_numeric_fields` | Vest `TarHeaderFmt` frontend | `proved` |
| PARSE-TAR-025 (magic/version profile and POSIX prefix gating) | `admit_tar_header` → `admit_tar_header_profile`; `TarVolume::parse` selects `h.prefix` for `PosixUstar` | accepted POSIX, GNU and V7 magic/version values; POSIX alone uses the prefix field at offsets 345 through 499 | `tar-header-admission-composition`, `tar-header-profile-admission` | `posix_prefix_and_gnu_header_are_distinct`, `all_official_plain_gzip_archives_scan_and_classify` | Vest frontend | profile admission `proved`; prefix wiring `native` |
| PARSE-TAR-011, PARSE-TAR-026, PARSE-TAR-027, PARSE-TAR-046 (numeric decoding, narrowing, raw admission under override) | `TarVolume::parse` → `admit_tar_header`; `tar_number::number` / `unsigned` | octal and GNU base-256 fold in `i128`; `mode` → `u32`, raw `size`/`uid`/`gid`/device numbers → `u64`, `mtime` → `i64`, in that order after profile admission | `tar-header-admission-composition`, `tar-number`, `tar-header-mode-narrowing`, `tar-header-mtime-narrowing`, `tar-unsigned-header-fields` | `numeric_conversion_boundaries_and_interior_padding`, `raw_size_is_admitted_even_when_pax_supplies_the_extent`, `raw_header_mtime_must_be_admitted_under_valid_pax_override` | none | `proved` |
| PARSE-TAR-033, PARSE-TAR-031 (ordinary type-flag mapping and device metadata) | `TarVolume::parse` → `classify_ordinary_entry_after_extent` → `classify_entry_type`; `retain_device_numbers` passes the admitted device fields to `TarEntry` | ordinary flag to `EntryType`; non-regular flags require an empty selected payload; unsupported flags give `UnsupportedEntry` | `tar-entry-extent-before-type-classification`, `tar-entry-type-output-mapping`, `tar-device-number-retention` | `ordinary_tar_entry_type_admission_matrix_is_explicit`, `pax_effective_payload_rejects_nonregular_entry`, `character_and_block_device_numbers_are_retained_from_raw_headers` | none | `proved` |
| PARSE-TAR-001, PARSE-TAR-002, PARSE-TAR-007, PARSE-TAR-008, PARSE-TAR-034 (size selection, padded extent, and ordinary type precedence) | `TarVolume::parse` → `payload_size` → `take_selected_entry_payload` (calls `take_entry_payload`); the same extent result goes to `classify_ordinary_entry_after_extent` and supplies `payload` and `next` | extensions select raw size; ordinary entries select effective PAX size or raw fallback; `Numeric`, `Limit`, or `Truncated` precedes type rejection; success advances to the exact padded end | `tar-payload-size-dispatch`, `tar-selected-payload-extent`, `tar-entry-extent-admission`, `tar-entry-extent-before-type-classification` | `ordinary_payload_extent_errors_precede_unsupported_type_classification`, `tar_payload_extent_boundaries_preserve_payload_padding_and_truncation_errors`, `ordinary_entry_admission_precedes_signature_footer_at_padded_cursor` | none | local contracts `proved`; parser composition `native` |
| PARSE-TAR-003, PARSE-TAR-040, PARSE-TAR-043, PARSE-TAR-044, PARSE-TAR-036, PARSE-TAR-037 (PAX record/key/value + first-error) | `verified::tar_pax::ingest` / `record`; `verified::tar_time::time`; `tar.rs` `pax` | 11-slot key map; counted length-through-LF records; decimal `size`/`uid`/`gid`; signed fractional time | `tar-pax-record`, `tar-pax-time` (contract); milestone-history lines 150–152, 184, 187, 190, 191 | `malformed_and_unsupported_pax_are_not_skipped` | none | `proved` |
| PARSE-TAR-006 (PAX global/local timing + real-entry consumption) | `verified::tar_pax::resolve_values`; `tar.rs` `resolved`/`pax` | global replace/delete, local merge, consume-after-accept | milestone-history line 153 | interleaved `x`/`L`/`K`/`g` archive | none | `proved` |
| PARSE-TAR-009, PARSE-TAR-010, PARSE-TAR-012..PARSE-TAR-017, PARSE-TAR-041, PARSE-TAR-042 (name/link/owner composition + charset) | `verified::tar_pax::nul_terminated_prefix`; `verified::tar_entry`; `tar.rs` `text`/`long` | PAX→GNU→raw precedence; NUL-truncated text; byte length precompute + `max_path_bytes`; UTF-8/BINARY charset | milestone-history lines 157–158, 160–165, 188–189, 196–197 | PAX path/BINARY official fixture; route/limit tests | Rust UTF-8 decoder (trusted) | `proved` |
| PARSE-TAR-018..PARSE-TAR-021, PARSE-TAR-038, PARSE-TAR-045 (metadata charge and count admission) | extension branch uses `take_selected_entry_payload`, `admit_extension_header_count`, `admit_extension_metadata_charge`; ordinary branch uses `admit_real_entry_count`, `entry_metadata_charge`, `admit_metadata_charge` | extension extent before count, metadata charge and content; ordinary type before count and output-field validation; checked charge before allocation | `tar-extension-extent-before-count-extent`, `tar-extension-extent-before-count-admission`, `tar-extension-metadata-charge`, `tar-real-entry-count-precedence`, `tar-entry-metadata-charge-formula`, `tar-entry-metadata-charge-admission` | `extension_header_count_is_bounded_before_content_interpretation`, `extension_metadata_limits_are_charged_before_interpreting_each_extension_kind`, `real_entry_count_is_bounded_before_output_field_interpretation`, `entry_metadata_charge_exact_limit_and_rejection_are_atomic` | allocation after charge is trusted | local contracts `proved`; parser ordering `native` |
| PARSE-TAR-005, PARSE-TAR-022, PARSE-TAR-039 (footer/termination profile and `entry_stream_bytes`) | `TarVolume::parse` → `dangling_override_at_eof` → `begin_tar_eof` → `footer(bytes, cursor, profile)` → `finish_tar_eof`; `footer` calls `footer_valid` | pending override wins at EOF; otherwise an invalid footer gives `Termination`; successful `entry_stream_bytes` is the padded end before any accepted footer or top-off | `tar-footer`, `tar-eof-finalization-precedence`, `tar-eof-footer-finalization`, `tar-entry-stream-offset` | `footer_profiles_are_explicit`, `eof_finalization_reports_dangling_override_before_footer_and_publishes_only_valid_volumes`, `ordinary_entry_admission_precedes_signature_footer_at_padded_cursor` | none | local contracts `proved`; parser composition `native` |
| PARSE-TAR-004 (unsupported extension/encoding diagnostics) | `TarVolume::parse` error mapping (`UnsupportedHeader`, `UnsupportedPax`, `UnsupportedEntry`, `TextEncoding`) | explicit diagnostic, never skip-by-guess | folded into the above per-key/per-profile proofs | `malformed_and_unsupported_pax_are_not_skipped` | none | `proved` |
| PARSE-ENTRY-001, PARSE-ENTRY-002, PARSE-ENTRY-003 (duplicity operation classification) | `TarEntry::classify` (data/signature prefixes) | five data + three signature prefixes; `snapshot`/`diff`/`deleted`/`multivol_*`/`signature` | none (native controller) | `all_official_plain_gzip_archives_scan_and_classify` | none | `native` |
| PARSE-TAR-001..046 (complete `TarVolume::parse` controller call order and whole-loop error precedence) | `TarVolume::parse` (whole loop) | full controller order, cumulative state, and cursor invariants | scoped contracts above | scoped regressions above | none | `deferred` (F-2, §4) |

`TarVolume::parse` rejects a short header as `Truncated` before header admission.
At a record boundary a full zero block starts footer processing. For a nonzero
header, `admit_tar_header` runs before size selection. The `L`/`K`/`x`/`g` flag
check selects the extension size rule early, while PARSE-TAR-034 requires
ordinary type admission after extent and padding. Both branches advance to the
verified padded cursor. At complete-record EOF or the first zero block, a
pending override takes precedence over footer validation.
`ordinary_entry_admission_precedes_signature_footer_at_padded_cursor` exercises
`Limit`, `Truncated`, `UnsupportedEntry`, `Termination`, and successful
publication at the exact padded offset using the same PAX-selected extent.

### 3.3 Chain/descriptor bridge — `ChainPlan` (`crates/core/src/chain.rs`) and the reader adapter

Public surface: `SetDescriptor::from_manifest_name(ObjectName) -> Result<SetDescriptor, DescriptorError>`;
`ChainPlan::new(&[SetDescriptor], full_anchor: usize, target: Timestamp, limits: ChainLimits) -> Result<ChainPlan, ChainError>`;
`ChainPlan::selected_set_at(position: usize) -> Option<(usize, SetDescriptor)>`;
`ChainPlan::sets() -> impl Iterator<Item = &SetDescriptor>`; plus the reader bridge
`Catalog::manifests()` and `read_snapshot_inner` (which consumes
`selected_set_at` per plan position).

| Requirement | Production symbol(s) | Independent semantic model | Existing proof reused | Native regression(s) | External assumption | Status |
| --- | --- | --- | --- | --- | --- | --- |
| PARSE-CHAIN-001 (completed descriptor revalidation) | `SetDescriptor::from_manifest_name` | `descriptor_model` (completed manifest kind; absent volume ordinal; full `start==end`, incremental `start<end`) | `chain-descriptor` (contract) | `descriptors_revalidate_completed_manifest_structure` | none | `proved` |
| PARSE-CHAIN-001, PARSE-CHAIN-002 (exact anchor/target + unique forward-contiguous selection + declared limits) | `ChainPlan::new` | `chain_model` / `scan_model` / `hops_model` / `prefix_shape` (exactly one outgoing incremental per hop; strictly forward; `max_records`/`max_metadata_bytes`/`max_candidate_checks`) | `chain-controller` (contract; 17 whole-module obligations) | `explicit_anchor_exact_target_and_borrowed_order`, `gaps_duplicate_intervals_and_dead_end_branches_fail_explicitly`, `metadata_record_and_candidate_budgets_are_independent`, `official_manifest_names_plan_all_plain_producer_profiles` | `try_reserve`/allocation (see §4) | `proved` |
| PARSE-CHAIN-001, PARSE-CHAIN-002 (selected-position projection → original descriptor identity) | `ChainPlan::selected_set_at`; `read_snapshot_inner` reads each selected position in order and uses the returned index in `manifest_objects` | `selected_set_at_model` (`position < len(indices)` ⇒ exact source index and descriptor value from the original slice; else `None`) | `reader-chain-plan-selected-accessor` (contract, using `ChainPlan::bounded_indices`) | `selected_plan_accessor_maps_each_position_to_its_stored_descriptor`, `official_reversed_object_order_preserves_manifest_descriptor_projection`, `original_official_local_objects_reconstruct_all_three_dates_and_restore_plans` | none | accessor `proved`; reader wiring `native` |
| PARSE-CHAIN-001 (descriptor table position/object index projection in the reader) | `Catalog::manifests`; `verified::reader_manifest_index::manifest_position`; `read_snapshot_inner` | `manifest_position` table-shape/bounds/position model | `reader-manifest-object-index` (contract, `gate = true`) | `verified::reader_manifest_index::tests::manifest_position_checks_table_shape_bounds_and_position_edges`, `official_reversed_object_order_preserves_manifest_descriptor_projection` | none | `proved` |
| PARSE-CHAIN-001, PARSE-CHAIN-002 (selected-set iterator adapter `sets()`) | `ChainPlan::sets()` maps stored indices to references in the borrowed descriptor slice | `selected(P)[j] = S[I[j]]`, exact count, order, and original pointer identity | `chain-controller` establishes valid selected indices, order and planning limits; `reader-chain-plan-selected-accessor` establishes the checked projection | `explicit_anchor_exact_target_and_borrowed_order` (multi-hop `[1, 2, 0]`, exact references), `full_only_plan_exposes_one_original_descriptor_reference` (one reference with zero candidate checks) | std slice/map iterator internals (see §4) | `native` |

`metadata_record_and_candidate_budgets_are_independent` checks that each of
`max_records`, `max_metadata_bytes`, and `max_candidate_checks` can reject a
plan on its own with `ChainError::Limit`. Six candidate checks are sufficient
for its two-hop case and five are rejected. `read_snapshot_inner` forwards
`self.limits.chain` to `ChainPlan::new`, which enforces the budgets before either
adapter can consume a plan. The reversed-object-order test checks
manifest object identity and exact full-then-incremental open order through
`read_snapshot_inner`.

## 4. External assumptions and deferred non-release claims

These are **named** boundaries; none silently turns project code into trusted code.

### 4.1 Trusted external (`trusted`)

- **Vest frontend / generated parsers** (`crates/core/src/generated/{names,tar,manifest_token,signature,delta}.rs`). Generated parser semantics are reviewed against requirements, not Verus-proved. Each tar/name/manifest-token/signature proof reuses a reviewed `lemma_*_refinement` to connect the generated wire model to the independent project model.
- **Rust standard-library slice/map iterator internals.** `ChainPlan::sets()` is
  `self.indices.iter().map(|i| &self.sets[*i])`; `Catalog::manifests()` is
  `.iter().enumerate().filter_map(...)`. Their observable order/identity is
  native-tested, but the `Iterator`/`Map`/`collect` internals are not proved
  (`docs/chain-selected-sets-acceptance.md` documents the boundary).
- **Allocation / allocator.** `ChainPlan::new` charges output capacity and calls
  `try_reserve`; the pinned Rust 1.98 empty-vector growth requests
  `max(input_count, 4)` slots, and the metadata charge covers those slots.
  `ChainError::Allocation` is an explicit infrastructure outcome after successful
  header validation. Allocator private heap overhead is not proved
  (`docs/chain-planning.md`).
- **Rust UTF-8 decoder** for PAX `path`/`linkpath`/`uname`/`gname` charset
  validation (PARSE-TAR-041/042).

### 4.2 Composition evidence and deferred non-release claims (`deferred`, with follow-ups)

- **F-1 — complete `parse_name` raw-grammar iff (`proved`).** The scanner
  already had exact per-candidate contracts, and all twelve route helpers had
  both success directions. The actual missing links were the public
  preflight-only contract and an outcome relation that permitted `Malformed`
  even when a raw-body model admitted a name. Dispatch now preserves reverse
  success, and both public/controller contracts equate their result with total
  `parse_name_grammar_model(input, config)`. Successful preflight also directly
  composes the existing configuration/basename models, avoiding vacuous chained
  quantifiers. The `names` milestone has `gate = true`, `proved = true`.
  The PR's Linux assurance run listed above passed with the gate enabled.
  [Raw-grammar acceptance](name-raw-grammar-iff-acceptance.md)
- **F-2 — complete `TarVolume::parse` controller refinement (`deferred`).**
  Issue #6 closes the bounded header obligation with the `admit_tar_header`
  contract and native evidence for extent, type and footer ordering in §3.2.
  Whole-loop error precedence, cursor invariants and extension-state refinement
  remain a follow-up under `tar-containers` (`gate = false`, `proved = false`).
- **F-3 — standard iterator adapter proof.** `ChainPlan::sets()` and
  `Catalog::manifests()` are native-tested but not Verus-proved (opaque
  `impl Iterator`). This is retained as a trusted boundary rather than deferred
  project proof; the issue explicitly excludes proving Rust standard-library
  iterator internals.

### 4.3 Deferred non-release producer/extension claims (out of grammar)

- Encrypted queued-restart `StartingPath` exceptions, footer-bearing/encrypted
  queued replay, SEIPDv2/v6, GnuPG AEAD, CMS/GPGSM `.p7m` decoding, sparse/other
  PAX keys, and additional historical producers remain out of the release grammar
  and are tracked elsewhere (PARSE-TAR-003 note, PARSE-ENV-007, PARSE-MAN-009).
  These are not rows of this plan.

## 5. Acceptance gates to be earned (real milestone names, unweakened)

The following `docs/assurance.toml` milestones cover composition acceptance.

| Milestone ID (assurance.toml) | Requirements | Current gate | Blocks |
| --- | --- | --- | --- |
| `names` | PARSE-NAME-001..007 | `gate = true`, `proved = true` | F-1 complete `parse_name` grammar iff passed hosted Linux assurance |
| `tar-containers` | PARSE-TAR-001..005 | `gate = false`, `proved = false` | F-2 whole `TarVolume::parse` controller (deferred) |
| `chain-planning` | PARSE-CHAIN-001, PARSE-CHAIN-002 | `gate = false`, `proved = false` | local `chain-controller` contract covers selection and budgets; the milestone spans broader chain requirements |
| `reader-chain-plan-selected-accessor` | PARSE-CHAIN-002 | `gate = false`, `proved = false` | selected-position accessor is proved; gate remains off pending reader composition |

Already-enabled `gate = true` name/tar/chain sub-milestones that this plan must
**not** weaken: `name-*` (clock/calendar/timestamp/short/long/trailer/prefix/
candidate/preflight/final-classification/volume/base36/decimal, etc.),
`reader-manifest-object-index`, `reader-volume-candidate-scan`,
`reader-volume-scan-cursor`, `manifest-token`, `manifest-records`, `signatures`,
`byte-path`. Further composition work adds or enables gates without weakening
these accepted sub-milestones.

## 6. Deliverable map

The original plan-only stage delivered:

- `docs/parser-chain-assurance-plan.md` (this document).
- Root `README.md`: workstream 5 status updated to point at this plan as the
  first criterion.
- `docs/milestone-history.md`: a note (no checkbox flips) pointing at this plan.

Subsequent F-1 acceptance added the total grammar composition proof, malformed
input regression matrix, and enabled `names` gate. The owner follow-up registers
the bounded tar regression in `docs/assurance.toml` and records the exact public
filename and selected-set evidence in this plan and milestone history.
[Raw-grammar acceptance](name-raw-grammar-iff-acceptance.md)
