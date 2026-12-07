# Reader orchestration and resource-accounting assurance plan

> Workstream 6, first stage. This is the **plan**: a finite
> requirement-to-production-symbol table for the four reader invariants named in
> [issue #7](https://github.com/ajrudzitis/duplinaut/issues/7). It does **not**
> add proofs, modify production code, or run `cargo xtask ci`; those are later
> stages. Sections 1–5 retain the planning-baseline status; §6 records the
> subsequent composition proof and its precise operation boundary.

The normative requirements live in
[`parsing-requirements.md`](parsing-requirements.md); the current orchestration
contract is [`reader-orchestration.md`](reader-orchestration.md); the accepted
proof declarations are in [`assurance.toml`](assurance.toml); and the open
slice-by-slice record is [`milestone-history.md`](milestone-history.md) item 48,
which remains unchecked ("complete resource accounting remain open").

---

## 1. Scope and exclusions

This plan covers the project-owned source-to-snapshot path in
`crates/core/src/reader.rs` and the bounded kernels it composes. It **does not**
claim:

- a **global or aggregate heap bound** — every owned budget below is a
  per-dimension retained-capacity/work/payload limit; they do not sum to a
  process-wide memory proof (`reader-orchestration.md` states this explicitly);
- a **cryptographic-primitive proof** — SHA1/MD5 (RustCrypto), rPGP packet
  parsing/decryption/signature, and bzip2/flate2 compression are trusted external
  boundaries (`openpgp-implementation.md`, `capabilities.md`); **tar parsing is
  project-owned** (`crates/core/src/tar.rs`, `crates/core/src/verified/tar_*.rs`,
  and the `tar-*` milestone family) — its proof boundary is described in §4;
- a **cancellation-latency or interruptible-syscall guarantee** — cancellation
  is *observed* at project checkpoints; blocking backend/syscall work is not
  interruptible by this reader;
- **S3 live execution** — that is [workstream 4](https://github.com/ajrudzitis/duplinaut/issues/5);
- **filesystem publication / frontend controller** — that is
  [workstream 7](https://github.com/ajrudzitis/duplinaut/issues/8);
- **complete iterator semantics** — `Vec`/slice/BTreeMap iteration and the
  `ChainPlan::sets()` adapter remain trusted standard-library boundaries.

`ValidatedSnapshot` construction is the single success gate for all four
invariants: any failure or observation described below returns before
`crates/core/src/reader.rs`'s final `Ok(ValidatedSnapshot { .. })`.

---

## 2. Requirement-to-symbol obligation table

Columns: **Req/Invariant** (real requirement IDs); **Production symbols**
(real `crate::path::symbol`); **Success/error postcondition**; **Owned budget
dimension(s)**; **Existing proof reused** (real `assurance.toml` proof id /
milestone); **Native regression(s)** (real `duplicity-core` test name); **External
operation retained as trusted**; **Status** (`already-proved` / `native-tested` /
`deferred-with-follow-up` / `trusted-external`).

**Status precision.** `already-proved` means the row's *scoped* scalar/helper
contracts are independently accepted in `assurance.toml` — it does **not** mean the
enclosing reader controller is proved. At the planning baseline every milestone that gates the
production composition is `proved = false` even where its listed contracts are
accepted (see §5): `reader-orchestration`, `reader-volume-work-reservation`,
`reader-set-completion-cursor`, `reader-publication-readiness`,
`reader-set-completion-cancellation-gate`, `reader-catalog-metadata-accounting`,
the `reader-evidence-*`/`reader-policy-summary-admission` set,
`multipart-metadata-admission`, `checked-stream-byte-accounting`, `local-source`,
`reader-chain-plan-selected-accessor`, `multipart-assembly`, `snapshot-state`, and
`openpgp-volume-admission`. A row whose postcondition spans that controller
composition (discovery, `read_snapshot_inner`, whole-loop publication, or failure
atomicity) is therefore `deferred-with-follow-up`, not `already-proved`.

### Invariant 1 — Identity and completeness

| # | Req | Production symbols | Postcondition | Budget | Proof reused | Native regression(s) | Trusted external | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1.1 | `PARSE-SOURCE-001`, `PARSE-CHAIN-001`, `PARSE-NAME-001`, `PARSE-NAME-005` | `reader::discover`, `reader::manifests`, `verified::reader_manifest_index::{manifest_tables_well_formed, manifest_position}`, `chain::SetDescriptor::from_manifest_name` | Discovery retains original keys/sizes/version-ETag tokens and opens no objects; `manifests()` projects each descriptor position to the exact stored object index and descriptor; duplicate keys/duplicate completed semantic identities reject with `DuplicateObject`/`DuplicateArtifact`; unknown/malformed/partial/`Pkcs7` names remain metadata-only diagnostics and never substitute for completed evidence; no `ValidatedSnapshot` on any rejection | `catalog_metadata_bytes`, `source.max_objects` | `reader-manifest-object-index` (`manifest_position`), `name-completed-artifact-policy` (`completed`), `chain-descriptor` / `chain-controller` | `verified::reader_manifest_index::tests::manifest_position_checks_table_shape_bounds_and_position_edges`, `official_reversed_object_order_preserves_manifest_descriptor_projection`, `discovery_diagnostics_crypto_and_limits_remain_distinct_from_validation`, the partial/PKCS#7 exclusion and unknown/malformed-sibling suites | `ObjectSource::list` identity-token provenance; standard sort/`Vec` allocation | deferred-with-follow-up (scalar `manifest_position`/`completed` proved; discovery/whole-reader composition unproved) |
| 1.2 | `PARSE-CHAIN-002`, `PARSE-NAME-005` | `verified::reader_volume_scan::required_volume_identity_matches`, `scan_required_volume_object`, `charge_volume_object`, `record_volume_candidate` | A required volume matches only a completed object of the exact set interval, set kind, and ordinal; partial/`Pkcs7` names never match; a second candidate yields `DuplicateArtifact`; none yields `MissingVolume { number }` | `max_object_checks` | `reader-volume-candidate-scan` (`reader-volume-scan-charge`, `reader-volume-unique-candidate`, `reader-volume-scan-composition-*`), `reader_accounting::charge_object_check` | `verified::reader_volume_scan::tests::required_volume_identity_matches_exact_project_fields`, `verified::reader_volume_scan::tests::volume_scan_charges_before_matching_and_rejects_a_second_candidate`, `missing_corrupt_and_ambiguous_objects_fail_explicitly`, the partial/PKCS#7 volume-exclusion suite | name parsing (Vest-generated), catalog slice enumeration | already-proved |
| 1.3 | `PARSE-GEN-005`, `PARSE-CHAIN-002` | `verified::reader_volume_scan::{reserve_volume_scan, start_volume_scan_cursor, advance_volume_scan_cursor, volume_scan_cursor_complete}`, `reader::read_snapshot_inner` | The reader reserves `checks + normalized_volume_count * object_count` before any candidate predicate, then requires the row-major cursor to visit each `(volume_index, object_index)` exactly once and `checks == reservation.final_checks` before `finish()`; short/incomplete/over scans return `ReaderError::Limit` | `max_object_checks` | `reader-volume-work-reservation` (`reader-volume-cumulative-work-reservation`), `reader-volume-scan-cursor` (`reader-volume-scan-cursor-*`, row-major lemmas) | `verified::reader_volume_scan::tests::volume_scan_reservation_checks_exact_cumulative_work_and_overflow`, `verified::reader_volume_scan::tests::volume_scan_cursor_matches_independent_row_major_dimension_matrix`, `verified::reader_volume_scan::tests::volume_scan_cursor_rejects_skips_reordering_and_extra_positions`, `reader_budget_edges_accept_exact_and_reject_one_less`, `official_reversed_object_order_preserves_manifest_descriptor_projection` | Rust `Vec`/slice iteration (exactly-once visitation not proved) | deferred-with-follow-up (cursor proved; reservation scalar accepted but milestone `proved=false`; `read_snapshot_inner` composition unproved) |
| 1.4 | `PARSE-CHAIN-002`, `PARSE-GEN-005` | `verified::reader_completion::{start_set_completion, advance_set_completion, commit_set_completion, set_completion_complete}`, `chain::ChainPlan::selected_set_at`, `reader::read_snapshot_inner` | The selected-set cursor advances only at the next planned position after `assembler.finish()` and the state transition succeed; every planned position must complete before `ValidatedSnapshot`; incomplete → `Limit`; skips/reorder/extra → `Limit` | (progress cursor; none) | `reader-set-completion-cursor` (`reader-set-completion-*`), `reader-chain-plan-selected-accessor` (`reader-chain-plan-selected-accessor`) | `verified::reader_completion::tests::set_completion_cursor_requires_every_successful_ordered_transition`, `verified::reader_completion::tests::set_completion_cursor_rejects_skips_reordering_and_failed_transition`, `selected_plan_accessor_maps_each_position_to_its_stored_descriptor`, `original_official_local_objects_reconstruct_all_three_dates_and_restore_plans` | `ChainPlan::sets()` standard-slice iterator | deferred-with-follow-up (scalar completion/accessor contracts accepted; both milestones `proved=false`) |
| 1.5 | `PARSE-SOURCE-001`, `PARSE-GEN-005` | `source::CheckedReader` (+ `verified::checked_read::*`), `reader::read_stored`, `local::read_validated` (+ `verified::local_read::advance_local_read_phase`) | Exact discovered size is admitted, read window is `min(remaining, buffer)`, EOF requires a zero-byte probe; short bodies → `UnexpectedEof`, excess → `InvalidData`, changed identity → terminal `Source(Changed)`; every case returns no snapshot | `source.max_stored_bytes`, `stored_buffer_bytes` | `checked-stream-byte-accounting` (six `checked-stream-*` contracts), `local-source` (`local-read-identity-commit-phases`) | `source::tests::first_latched_terminal_error_is_preserved_for_replay`, `checked_stream_requires_exact_size_and_real_eof`, `terminal_failure_cannot_be_hidden_by_another_eof_probe`, `identity_cancellation_and_exact_body_failures_publish_no_snapshot`, `local::tests::failed_pre_or_post_validation_returns_no_read_commit`, `official_reader_late_final_incremental_volume_change_returns_no_snapshot` | backend `Read` truthfulness; `fstat`/`statat` identity facts; filesystem behavior | deferred-with-follow-up (six `checked-stream-*`/`local-read` contracts accepted; milestones `proved=false`; no-snapshot publication unproved) |

### Invariant 2 — Resource admission

| # | Req | Production symbols | Postcondition | Budget | Proof reused | Native regression(s) | Trusted external | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2.1 | `PARSE-GEN-005` | `reader::discover`, `verified::catalog_accounting::{initialize_catalog_metadata, charge_catalog_object_metadata}` | Listed-capacity, `Catalog` shell, and per-object key/ETag/version/descriptor/index slots are charged before any catalog allocation; exact-limit accepts, one-short or multiply/add overflow rejects atomically with `ReaderError::Limit` | `catalog_metadata_bytes` | `reader-catalog-metadata-accounting` (`reader-catalog-metadata-initial-charge`, `reader-catalog-metadata-object-charge`) | `verified::catalog_accounting::tests::catalog_metadata_initial_charge_checks_exact_limit_and_overflow`, `verified::catalog_accounting::tests::catalog_metadata_object_charge_is_atomic_and_bounded`, `catalog_metadata_budget_rejects_before_catalog_construction` | `source.list` internals, allocator behavior, string-capacity provenance | deferred-with-follow-up (charge kernels accepted; `reader-catalog-metadata-accounting` `proved=false`; discover composition unproved) |
| 2.2 | `PARSE-GEN-005`, `PARSE-MULTI-003` | `multipart::MultipartAssembler::new`, `verified::multipart_metadata::reserve_multipart_metadata` | `max(4, raw_record_count)` logical slots are reserved before `Manifest::volumes()` or the occurrence vector; overflow/over-limit → `AssemblyError::Limit` | `assembly` metadata byte limit | `multipart-metadata-admission` (`multipart-metadata-reservation`) | `verified::multipart_metadata::tests::multipart_metadata_reservation_checks_exact_short_and_overflow`, `multipart_metadata_budget_admits_exact_charge_and_rejects_before_normalization` | normalization allocations, allocator growth | already-proved |
| 2.3 | `PARSE-GEN-005` | `reader::read_snapshot_inner` (inline `max(4) * 2 * size_of::<&VolumeRecord>()` normalization-view check) | The extra iteration view is charged by checked multiply and rejected above `normalization_metadata_bytes` before `manifest.volumes()` | `normalization_metadata_bytes` | (none — inline source-reviewed checked arithmetic, not a Verus proof) | `reader_budget_edges_accept_exact_and_reject_one_less` | `Vec` capacity behavior | deferred-with-follow-up |
| 2.4 | `PARSE-GEN-005` | `verified::reader_volume_scan::{reserve_volume_scan, charge_volume_object}`, `verified::reader_accounting::charge_object_check` | Cumulative volume-matching work is reserved before the first predicate; each candidate is charged exactly one check before identity inspection; exact/one-short/overflow → `Limit` | `max_object_checks` | `reader-volume-work-reservation`, `reader-volume-candidate-scan`, `reader_accounting` | `volume_scan_reservation_checks_exact_cumulative_work_and_overflow`, `volume_scan_charges_before_matching_and_rejects_a_second_candidate`, `reader_budget_edges_accept_exact_and_reject_one_less` | catalog enumeration | already-proved |
| 2.5 | `PARSE-GEN-005` | `source::CheckedReader` (`admit_checked_size`, `choose_checked_read_window`, `commit_checked_read_window`, `advance_checked_read`, `decide_checked_eof_probe`, `read_failure_transition`), `reader::read_stored` | Remaining-byte state advances only by valid positive counts within the selected window; stored-body size is admitted against `stored_buffer_bytes` and `max_stored_bytes` before allocation; overflow/zero/over-remaining fail closed | `max_stored_bytes`, `stored_buffer_bytes`, `decoded_manifest_bytes`, `assembly.envelope` | `checked-stream-byte-accounting` (six `checked-stream-*` contracts) | `verified::checked_read::tests::read_failure_transition_retries_interrupts_and_preserves_first_terminal_error`, `verified::checked_read::tests::checked_size_admission_preserves_exact_bounded_initial_remaining`, `verified::checked_read::tests::checked_read_window_is_exact_min_and_bounded_by_both_inputs`, `verified::checked_read::tests::checked_eof_probe_requires_zero_remaining_and_a_one_byte_result`, `checked_reader_windows_never_exceed_buffer_or_remaining_size`, `cancellation_and_size_limits_fail_before_delivery`, `reader_budget_edges_accept_exact_and_reject_one_less` | backend `Read`, buffer allocator | already-proved |
| 2.6 | `PARSE-GEN-005`, `PARSE-ENV-022` | `reader::{record_plain, record_evidence, policy_summary, source_metadata_charge}`, `verified::evidence_metadata::{reserve_evidence_record, source_metadata_charge, admit_certificate_version, certificate_metadata_charge}`, `verified::evidence_accounting::charge_evidence_comparisons`, `verified::policy_metadata::reserve_policy_summary` | Each object/metadata/certificate-version/comparison/summary charge runs before its reserve/push; exact-limit accepts, one-short/overflow rejects with `ReaderError::Limit`; a rejected scan leaves counters and published object lists unchanged | `EvidenceLimits::{max_objects, max_metadata_bytes, max_certificate_versions, max_comparisons}` | `reader-evidence-metadata-reservation`, `reader-source-metadata-charge`, `reader-evidence-comparison-charge`, `reader-certificate-version-admission`, `reader-certificate-metadata-charge`, `reader-policy-summary-admission` | `verified::evidence_metadata::tests::evidence_record_reservation_checks_exact_limits_and_overflow`, `verified::evidence_metadata::tests::source_metadata_charge_checks_exact_formula_and_overflow`, `verified::evidence_metadata::tests::certificate_version_admission_checks_exact_limits_and_overflow`, `verified::evidence_metadata::tests::certificate_metadata_charge_checks_exact_formula_and_overflow`, `verified::evidence_accounting::tests::evidence_comparison_charge_checks_exact_limit_and_overflow`, `verified::policy_metadata::tests::policy_summary_reservation_checks_exact_limits_and_overflow`, `reader::crypto_evidence_tests::evidence_record_metadata_reservation_precedes_plain_and_crypto_retention`, `reader::crypto_evidence_tests::certificate_metadata_limit_is_checked_before_new_certificate_retention` | certificate equality/dedup decision, clone/`Vec` capacity, string-capacity provenance | deferred-with-follow-up (charge kernels accepted; six milestones `proved=false`; evidence-loop atomicity unproved) |
| 2.7 | `PARSE-GEN-005`, `PARSE-GEN-003` | `state::{check_counts, allowed_file_bytes, subtract_charges}`, `reader::read_snapshot_inner` (state transitions) | Live state-transition budget and checked charge subtraction admit exact limits, reject one-short, and fail closed on underflow without partial state | `state` limits | `snapshot-state` (`state-budget-arithmetic`, `state-budget-limits`, `state-file-allowance`, `state-charge-subtraction`) | `exact_payload_entry_and_live_limits_accept_without_spare_budget`, `exact_metadata_and_live_metadata_limits_include_transition_scratch`, `componentwise_subtraction_rejects_each_underflow`, `resulting_and_live_limits_prevent_partial_state_success` | `BTreeMap`/ordered-map internals | deferred-with-follow-up (state kernels accepted; `snapshot-state` `proved=false`; partial-state atomicity unproved) |

**Invariant 2 honesty note.** The individual rows are proved scalar transitions with native
exact/one-short/overflow regressions. No row establishes an aggregate or global heap
bound: the state controller's live-transition budget explicitly excludes retained catalog,
manifest/network buffers, and backend allocations, and every accounting kernel treats
capacity/size inputs as supplied facts (`reader-orchestration.md`, `assurance.toml`
`reader-catalog-metadata-accounting` / `reader-evidence-*` rationales). **Complete
aggregate accounting remains `deferred-with-follow-up`** (milestone-history item 48).

### Invariant 3 — Authenticated admission and failure atomicity

| # | Req | Production symbols | Postcondition | Budget | Proof reused | Native regression(s) | Trusted external | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3.1 | `PARSE-ENV-017`, `PARSE-ENV-020`, `PARSE-ENV-024`, `PARSE-MULTI-003` | `verified::openpgp_admission::{OpenPgpAdmission, decode_after_digest, commit_openpgp}`, `multipart::push_openpgp_volume`, `envelope::verify_stored_digests` | Stored-byte digest verification, decode, tar validation, and commit are staged; the cursor advances only through a digest → authenticated → tar-validated permit; `reject()` latches without movement, so a failed stage cannot publish | `crypto_limits.{stored,authenticated,decoded,expanded,packet_body}_bytes`, `assembly.envelope`, `assembly.tar` | `openpgp-volume-admission` (`openpgp-admission-cursor` on `commit_openpgp`) | `admission_cursor_advances_only_after_digest_authentication_and_tar_stages`, `rejected_authenticated_stage_keeps_the_normalized_ordinal`, `digest_failure_and_precancel_do_not_advance_admission`, `authenticated_malformed_tar_is_rejected_before_admission_advances`, `original_encrypted_chains_reconstruct_each_official_date_with_bounded_evidence` | SHA1/MD5, rPGP crypto/decode (pinned) — tar parsing project-owned; factual call order source-reviewed, not proved | deferred-with-follow-up (cursor contract accepted; `openpgp-volume-admission` `proved=false`, `reviewed=false`) |
| 3.2 | `PARSE-MULTI-003`, `PARSE-MULTI-004`, `PARSE-MULTI-006` | `multipart::{push_openpgp_volume, push_stored_volume, finish}`, `verified::multipart_finish::finish_gate`, `verified::multipart_empty_volume::admit_empty_volume`, `verified::multipart_representation::admit_representation` | Finish is `Poisoned` before `Incomplete` before `Ready`; pending/partial state cannot reach `Ready`; a mismatching authenticated nonfinal top-off is `TarError::Termination` without ordinal advancement; mixed ordinary/multipart representation for one path is rejected | `assembly` envelope/tar limits | `multipart-finish-gate`, `multipart-empty-volume-admission`, `multipart-representation-admission` | `finish_poisoned_precedes_incomplete_when_pending_entry_remains`, `empty_volume_after_nonfinal_part_does_not_complete_logical_entry`, `every_failure_class_latches_poison_before_publication`, `multipart::openpgp_tests::authenticated_nonfinal_topoff_must_match_regenerated_ciphertext_prefix`, `public_reader_rejects_authenticated_nonfinal_ciphertext_topoff_mismatch` | crypto decoding (pinned) — tar parsing project-owned; `started_paths` map identity (path/map identity not proved) | already-proved |
| 3.3 | `PARSE-ENV-008`, `PARSE-ENV-009`, `PARSE-ENV-012`, `PARSE-ENV-013`, `PARSE-ENV-018`, `PARSE-ENV-019`, `PARSE-ENV-021`, `PARSE-ENV-023` | `openpgp::{read_ciphertext, decode}`, `reader::{read_snapshot_with_crypto, read_snapshot_inner}` | Signer-required reads reject plain/gzip or unsigned required objects with typed `CryptoError::Unsigned`; wrong credentials / mutated MDC / unsupported PKESK return typed crypto errors with no snapshot and no secret disclosure; manifest signer rejection precedes any volume open; evidence distinguishes integrity-only from authorized records | `OpenPgpLimits` (full table in `openpgp-implementation.md`) | (none — crypto primitives trusted) | `signer_policy_rejects_integrity_valid_unsigned_symmetric_full_volume`, `signer_policy_rejects_plain_incremental_after_signed_encrypted_full`, `public_crypto_reader_rejects_wrong_symmetric_credentials_without_snapshot_or_secret_disclosure`, `public_crypto_reader_rejects_authenticated_manifest_ciphertext_mutation`, `public_crypto_reader_rejects_unsupported_pkesk_algorithm_without_snapshot`, `public_signed_manifest_signer_rejection_precedes_volume_open`, `public_rsa2048_pkesk_full_snapshot_matches_official_oracle`, `public_aes128_symmetric_full_snapshot_matches_official_oracle`, `public_ed25519_signing_subkey_full_snapshot_records_primary_and_component`, `public_expired_primary_signature_remains_authorized_offline` | pinned rPGP 0.21.0 packet/crypto/signature, compression | native-tested |
| 3.4 | `PARSE-ENV-022`, `PARSE-ENV-024` | `reader::{record_evidence, record_plain, policy_summary}` (error propagation), `reader::read_snapshot_inner` | A rejected evidence admission returns `ReaderError::Limit`/`Allocation` before append and propagates to no snapshot; provisional evidence/state are dropped on any error path | `EvidenceLimits` | `reader-evidence-*` / `reader-policy-summary-admission` (same as 2.6) | `public_reader_rejects_evidence_record_metadata_before_snapshot_publication`, `public_reader_rejects_oversized_policy_summary_before_snapshot_publication`, `crypto_decoded_and_each_receipt_bound_fail_through_catalog_reader` | none beyond 2.6 | deferred-with-follow-up (same `proved=false` set as 2.6; whole-loop atomicity unproved) |

**Invariant 3 honesty note.** Primitive correctness (digest, crypto) is `trusted-external`; tar parsing is project-owned (see §4);
the project-owned stage cursor/finality and finish gates are `already-proved`; the full
plain + three OpenPGP chains are `native-tested`. Failure atomicity is currently realized by
safe-Rust immutability plus typed-error propagation — **there is no whole-reader Verus
controller proof that a failed admission leaves prior state observably unchanged**, so that
whole-loop atomicity obligation is `deferred-with-follow-up`.

### Invariant 4 — Cancellation / publication

| # | Req | Production symbols | Postcondition | Budget | Proof reused | Native regression(s) | Trusted external | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 4.1 | `PARSE-ENV-024`, `PARSE-CHAIN-002`, `PARSE-GEN-005` | `verified::reader_completion::{snapshot_publication_readiness, commit_set_completion}`, `reader::read_snapshot_inner` | Publication-ready requires a complete selected-set cursor, present state, and a clear final cancellation observation; precedence is incomplete → `Limit`, cancelled → `Cancelled`, absent state → `ChainError::Missing` | (none) | `reader-publication-readiness` (`reader-publication-readiness`), `reader-set-completion-cancellation-gate` (`reader-set-completion-cancellation-gate`) | `verified::reader_completion::tests::publication_readiness_requires_completion_state_and_clear_cancellation`, `verified::reader_completion::tests::set_completion_commit_requires_clear_post_transition_cancellation_observation`, `identity_cancellation_and_exact_body_failures_publish_no_snapshot` | `AtomicBool` observation (treated as a supplied Boolean) | already-proved |
| 4.2 | `PARSE-ENV-024` | `reader::{discover, read_stored, read_snapshot_inner}`, `source::{Cancellation, CheckedReader}` | Observed cancellation at discovery, per-set/per-volume/per-object, or pre/post-read checkpoints returns `Source(Cancelled)` and no snapshot | (none) | (observation only) | `official_reader_cancellation_at_first_incremental_manifest_open_returns_no_snapshot`, `official_reader_cancellation_at_first_incremental_volume_open_returns_no_snapshot`, `cancellation_at_stored_digest_checkpoint_prevents_openpgp_decode`, `cancellation_after_native_decode_prevents_tar_validation_and_commit`, `public_catalog_cancellation_after_stored_digest_returns_no_snapshot`, `public_catalog_cancellation_after_native_decode_returns_no_snapshot` | blocking backend/syscall work (not interruptible) | native-tested |
| 4.3 | `PARSE-ENV-024` | `source::Cancellation` (`Arc<AtomicBool>`, Release/Acquire) | The atomic-load observation is the documented boundary; a cancel that lands after the final observation but before publication is **not** excluded — no race-freedom or latency claim is made | (none) | (none) | (none — boundary documentation only) | std atomic semantics and memory ordering | trusted-external |

---

## 3. The four invariants

### 3.1 Identity and completeness

Original immutable catalog descriptors and conditional identities are bound to each
required object read. `Catalog::discover` retains the `StoredObject` identities it was
handed without cloning key/ETag/version strings, classifies names via `parse_name`, and
builds the `manifest_objects` / `descriptors` projection; `Catalog::manifests()` reuses the
proved `manifest_position` to return the exact `(descriptor_position, &StoredObject,
&SetDescriptor)` tuple (row 1.1). Duplicate keys and duplicate completed semantic
identities (including cross-envelope aliases) are rejected at discovery, and
unknown/malformed/partial/`Pkcs7` names never substitute for completed evidence.

Each selected set is required exactly once in plan order by `ChainPlan::selected_set_at`
plus the `reader_completion` cursor (row 1.4), and each normalized volume exactly once in
planned order by the `reserve_volume_scan` / `advance_volume_scan_cursor` /
`volume_scan_cursor_complete` composition plus the required-volume identity predicate
(rows 1.2–1.3). Missing, duplicate, ambiguous, short/excess, and changed-identity cases
all return before `ValidatedSnapshot` (row 1.5).

**Project-owned composition already proved (gate enabled):** the descriptor projection
(`reader-manifest-object-index`), the required-volume identity predicate and
charge-before-predicate candidate accumulation (`reader-volume-candidate-scan`), and the
row-major cursor (`reader-volume-scan-cursor`). **Scalar contracts independently accepted
but milestone still `proved = false`:** the cumulative reservation
(`reader-volume-work-reservation`) and the selected-set completion cursor
(`reader-set-completion-cursor`). **Native conditional-source regressions exercised:** the
late-final-manifest and late-final-volume `Source(Changed)` cases, the reversed-listing
descriptor projection, and the partial/PKCS#7 exclusion suites all preserve no-snapshot
behavior and exact open sets.

**Residual:** exactly-once visitation is stated by the cursor contract but the enclosing
Rust `for` loops rely on standard slice iteration, which is trusted and not proved; the
backend's `Source(Changed)`/`Source(Missing)` classification is a trusted conditional-read
fact. These are recorded in the milestone rationales and remain open (not discharged here).

### 3.2 Resource admission

The retained catalog, manifest normalization, volume-matching work, multipart/state and
authentication-evidence charges are composed **before** their corresponding owned
allocations/actions. Rows 2.1–2.7 enumerate the per-dimension transitions and their
exact-limit, one-short/one-over, and arithmetic-overflow cases (each has a direct Verus
helper test plus a reader-level boundary regression). The explicit exclusions are named in
every milestone rationale and repeated in §4: `source.list` internals, `Vec`/string
capacity provenance, allocator behavior, clone capacity, certificate dedup equality, and
`BTreeMap` internals are trusted; the state controller's live-transition budget excludes
retained catalog, manifest/network buffers, and backend allocations.

**No aggregate/global heap or cancellation-latency claim follows** from these local
budgets. The `normalization_metadata_bytes` view (row 2.3) has no dedicated Verus proof
today — it is inline source-reviewed checked arithmetic with a native regression only, so
it is `deferred-with-follow-up`. Complete aggregate accounting (the sum across dimensions,
and whole-loop atomicity) remains the explicitly open obligation of milestone-history item 48.

### 3.3 Authenticated admission and failure atomicity

Digest, crypto, and tar admission are connected to multipart/state commitment so that
failed integrity, signer policy, nonfinal top-off, incomplete assembly, or failed evidence
admission cannot publish a successful snapshot. The OpenPGP admission cursor enforces
digest → authenticated → tar-validated → commit (row 3.1); the multipart finish gate,
empty-volume admission, and representation guard prevent incomplete/pending/mixed
assemblies from reaching `Ready` (row 3.2); signer policy and the typed negative errors
cover the official plain chain plus the three recorded OpenPGP chains (symmetric, public
key, signed) and the supplemental RSA/AES/Ed25519/expired probes (row 3.3); and evidence
admission failures propagate to no snapshot (row 3.4). Primitives remain pinned trusted
libraries (rPGP 0.21.0, RustCrypto digests, bzip2/flate2).

**Failure atomicity boundary:** the reader builds state in a local `Option<SnapshotState>`
and drops provisional values on error, so a failed admission does not publish — but this is
safe-Rust structure plus typed-error propagation, not a Verus proof that prior provisional
state is *observably* unchanged. That whole-loop atomicity and the native wrapper's factual
digest/decrypt/tar call order (currently source-reviewed in
`OpenPgpAdmission::verify_stored_digest` / `decode_after_digest`) are the two residual
project-owned obligations for this invariant.

### 3.4 Cancellation / publication

Observed cancellation at the project checkpoints and at the final readiness gate cannot
return a successful snapshot. `snapshot_publication_readiness` and `commit_set_completion`
are the accepted readiness/commit contracts (row 4.1); the discovery/read/scan/finalization
and worker-handoff checkpoints are covered by the native cancellation observations
(row 4.2), including the
two post-digest / post-decode checkpoints inside the private OpenPGP path. The external
atomic-read boundary is `Cancellation::is_cancelled()` (`Arc<AtomicBool>`, Release/Acquire),
and a cancellation observed **after** the final check is out of scope (row 4.3): the
reader does not claim interruptible syscalls, fixed latency, or race freedom after the last
observation. This is documented, not proved.

---

## 4. External assumptions and non-release follow-ups

**Retained as trusted external** (named, matching `capabilities.md` §Trusted boundaries):

- Rust compiler, standard library, allocator, generated Vest/Verus code and toolchain;
- `Vec`/slice/BTreeMap iteration and the `ChainPlan::sets()` adapter;
- SHA1/MD5 (RustCrypto), rPGP 0.21.0 packet/decryption/signature, bzip2/flate2 compression;
- `ObjectSource` backend `Read` truthfulness and conditional-read identity facts
  (`Source::Changed`/`Missing`), `fstat`/`statat` results;
- `AtomicBool` memory ordering and `Cancellation::is_cancelled()` observation semantics;
- backend allocations, string/`Vec` capacity provenance, allocator growth behavior.

Tar parsing is **not** a trusted external primitive: it is project-owned
(`crates/core/src/tar.rs`, `crates/core/src/verified/tar_*.rs`, and the `tar-*`
milestone family). Its component dependency is the `tar-containers` controller
gate (`gate = false`, `proved = false`), whose scoped header/checksum/extent/PAX
helpers are already accepted but whose complete `parse` refinement is this
workstream's remaining tar proof boundary.

**Required future work before issue #7 closes** (project-owned composition, per the
`reader-orchestration` gate; the global heap proof is excluded):

1. Whole-loop failure atomicity (milestone-history item 48): a Verus controller
   proof that a failed admission leaves prior state observably unchanged — the
   `reader-orchestration` gate stays `proved = false` until done.
2. The `normalization_metadata_bytes` view (row 2.3): its inline checked
   arithmetic is project-owned and needs a dedicated Verus proof.
3. Project-owned tar parsing composition (the `tar-containers` controller) and the
   factual OpenPGP **call order** (digest → decode → tar-validate → commit): the
   ordering is project-owned orchestration and must be proved; only the
   digest/decode *implementations* are external.

**Genuinely external assumptions** (trusted, never project-owned — not required to
close issue #7):

- the pinned crypto primitives (SHA1/MD5, rPGP 0.21.0, bzip2/flate2);
- Rust iterator semantics and backend identity comparison (standard library and
  `ObjectSource` backend facts);
- backend allocation/`Vec`/string capacity provenance and the `AtomicBool`
  observation boundary.

**Out of scope** (explicitly not required, even at issue #7 close):

- a global or aggregate heap bound (issue #7 excludes it);
- cancellation races after the final observation and interruptible-syscall latency
  (`reader-publication-readiness`, `reader-set-boundary-cancellation-observation`).

These correspond exactly to the "remain open" language already recorded in
`assurance.toml` and `milestone-history.md`; nothing here silently closes them.

---

## 5. Acceptance gates to be earned

Real `assurance.toml` milestone names with their literal flags at this head.
`proved` is the milestone-level flag: it is `false` even where a milestone's listed
scoped scalar/helper contracts are independently accepted, because the production
composition remains outstanding. `proof_required = false` marks a native-only
observation/compatibility gate that makes no Verus claim.

**Enabled and proved (`gate = true`, `proved = true`, `proof_required = true`):**
`reader-manifest-object-index`, `reader-volume-candidate-scan`,
`reader-volume-scan-cursor`.

**Enabled, native-only (`gate = true`, `proved = false`, `proof_required = false`):**
`reader-final-volume-digest-failure-observation`,
`reader-set-boundary-cancellation-observation`, `openpgp-unsigned-volume-signer-policy`,
`openpgp-rsa-pkesk-compatibility`, `openpgp-manifest-signer-before-volume`,
`openpgp-signing-subkey-compatibility`, `openpgp-expired-historical-signer`,
`openpgp-aes128-symmetric-compatibility`, `openpgp-aes192-symmetric-compatibility`.

**`gate = false`, `proved = false`, `proof_required = true` (scoped scalar/helper
contracts accepted; milestone-level composition proof outstanding):**
`reader-volume-work-reservation`, `reader-set-completion-cursor`,
`reader-publication-readiness`, `reader-set-completion-cancellation-gate`,
`reader-catalog-metadata-accounting`, `reader-evidence-metadata-reservation`,
`reader-source-metadata-charge`, `reader-evidence-comparison-charge`,
`reader-certificate-version-admission`, `reader-certificate-metadata-charge`,
`reader-policy-summary-admission`, `multipart-metadata-admission`,
`checked-stream-byte-accounting`, `local-source`, `reader-chain-plan-selected-accessor`.

**Umbrella to be earned by this workstream:**
`reader-orchestration` (currently `gate = false`, `proved = false`) — the four rows in §2
are the finite obligation set whose composition and exact-source `cargo xtask ci`, hosted
Linux assurance, and Duvet Pages evidence will close it. `openpgp-volume-admission`
(`gate = false`, `proved = false`, `reviewed = false`) and `openpgp-reader-edge-tests`
(`gate = false`, `proved = false`) are the companion OpenPGP gates; `multipart-assembly`,
`chain-planning`, and `snapshot-state` (each `gate = false`, `proved = false`) remain the
broader component gates this plan depends on but does not itself close.

The plan's own completion criterion is: each row in §2 is independently reviewed, its
native regressions trace through Duvet, and the whole set passes a fresh exact-source
pinned `cargo xtask ci` with hosted assurance and Duvet Pages — with no required
project-owned row discharged solely by a helper proof or an unexamined call-order
assertion. Residual source/SDK/crypto/iterator/allocator assumptions and the non-release
follow-ups of §4 stay explicit.


## 6. Composition proof at the native operation boundary

The gap at baseline `aad5d7d` was **composition**, rather than missing scalar
arithmetic. `reader.rs:717–1007` implemented `read_snapshot_inner` without an
`ensures` contract: the selected-set loop (`:743`), reserved volume/object loops
(`:837–876`), post-state commit (`:974–987`), and publication (`:989–1006`) were
connected only by native control flow. The independent contracts were already
present at `reader_completion.rs:95,130`, `reader_volume_scan.rs:627,671,1131`,
and `reader_manifest_index.rs:63`. Task #1 had also discharged the former row
2.3 gap in `reader_accounting.rs:24`; that row's inline-arithmetic description
above is historical.

The production reader now composes those kernels through
`verified::reader_orchestration`. Each executable helper has an exact, total
model, including every rejection branch. The refinement is deliberately on the
extracted helpers, not an assertion that Verus checks the entire native I/O
function body.

| Invariant | Composition established | Operation boundary retained |
| --- | --- | --- |
| Identity/completeness | `selected_reader_set` binds the next completion position and plan length to the proved exact descriptor accessor. `begin_reader_set` reserves cumulative work before a scan; `scan_reader_object` reuses the charged identity/candidate step and permits only the current unadmitted volume. `reader_volume_candidate` requires the entire row. `reader_set_fold_is_exact` accepts precisely the indexed, contiguous sequence of successful set receipts, linking cumulative work across sets. | Original catalog keys/tokens, parsed descriptors/names/normalized volumes, and ordinary slice/iterator projections retain their existing provenance boundaries. Discovery/parser internals are not newly proved here. |
| Resource admission | The reservation, cursor, and work counter are held together in `ReaderSet`. Initialization and scan/admission transitions preserve `reader_set_valid`; set completion requires all normalized volumes admitted, the cursor complete, and checks equal the reserved final count. `reader_set_commit_covers_exact_volume_domain` reuses the existing row-major bijection theorem. The normalization check still runs before `manifest.volumes()`. | Existing catalog, source, manifest, normalization, multipart, state, and evidence budget kernels retain their independent dimensions. No allocator-capacity, aggregate-heap, or primitive-internal accounting proof is added. |
| Authenticated admission/failure atomicity | The native container/authentication and evidence operations produce one `Result`. `admit_reader_volume_result` consumes that actual result before advancing the volume. Assembly completion and state transition likewise produce an actual `Result`; `commit_reader_set_result` returns state and progress together only after success. Errors retain their original payload and take precedence over later cancellation observations. | Digest, crypto, tar, multipart, state, and evidence operation results are inputs at this composition boundary. Their internal semantics and the separate component milestones are unchanged; success is not a new proof of those internals. |
| Cancellation/publication | Post-volume and post-state cancellation observations prevent progress. `publish_reader` consumes the provisional **state/evidence pair**, calls the existing final readiness gate, and returns that exact pair only after all planned sets complete and final cancellation is clear. `reader_orchestration_publication_is_exact` composes the full set fold with that gate. `reader_publication_covers_every_volume_scan` connects successful publication to every complete, admitted scan domain. The sole `ValidatedSnapshot` constructor follows this gate. | Cancellation is an observed Boolean at checkpoints; cancellation after the final observation and interruptible I/O/latency are outside the claim. Rust ownership/error propagation and the native operation adapters remain the language/adapter boundary. |

No event transcript or additional vector is allocated at runtime: the ordered
receipt fold and indexed acceptance predicate are specifications only. Native
loops retain their standard-library iteration boundary, while the executable
progress gates reject skips, repeats, reordering, incomplete rows/sets, and
unadmitted work independently of the enumeration mechanism. The four new
`composed_reader_*` tests exercise multi-set cumulative work and publication,
ordering violations, missing/duplicate candidates, exact/short/overflow budgets,
failed operation results, and post-admission cancellation. Existing late-failure,
partial/PKCS#7, normalization, budget, and official-chain regressions remain
required by the milestone.

`reader-orchestration` is now `proved = true`, `gate = true` for this composition
contract. This does not flip the broader `complete-reader`, discovery, source,
evidence, multipart, state, or OpenPGP component milestones, or claim the global
accounting explicitly excluded in §1. Full fresh verification, Duvet coverage,
named-test validation, formatting, Clippy, and workspace tests are enforced by
`cargo xtask ci`; hosted Linux/Pages evidence remains a separate execution record.
