# Hosted acceptance evidence inventory (workstream 3, issue #4)

This file is the finite baseline inventory required by
[issue #4](https://github.com/ajrudzitis/duplinaut/issues/4), workstream 3
("reconcile hosted acceptance evidence"). It enumerates every locally complete
acceptance still marked as awaiting hosted Linux assurance and/or Duvet Pages
publication at the pinned baseline, plus the surrounding status of that
reconciliation.

This inventory is **descriptive**: it pins the baseline and records the
outstanding hosted gates. It does not run hosted CI, link any successful hosted
run for these rows, or flip any checkbox. Linking successful hosted runs,
repairing failures, and the final independent review are later steps that
require real GitHub Actions runs.

## Baseline

- **Baseline `main` commit:** `cac4e6005a4f86b6b0857fd4930175cb2873b2ce`
  (`docs: close browsing and restoration workstream and track remaining work`).
- **Hosted platform/toolchain:** Rust 1.98.0 (pinned) on GitHub-hosted Linux
  x86_64 `ubuntu-24.04`, per [`.github/workflows/assurance.yml`](../../.github/workflows/assurance.yml).
- **Hosted gate command:** `source tools/env.sh && cargo xtask ci`.
- **Duvet Pages publication:** the `publish-duvet-report` job deploys the
  generated Duvet report to GitHub Pages after a successful `cargo xtask ci` on
  a push to `main`.

"Required target" for every outstanding row below is therefore **hosted Linux
assurance (`cargo xtask ci`) and Duvet Pages publication**; the "outstanding
gate" is the same two results, recorded verbatim from each milestone's text.
Local receipts are the exact source SHA-256 values already recorded in the
milestone text; rows whose milestone text records no SHA-256 are marked "none
recorded".

## Outstanding hosted evidence — 38 rows

### OpenPGP and reader-composition gates (8)

| # | Milestone / requirement | Local source receipt (SHA-256) | Required test/proof symbols | Outstanding gate |
| --- | --- | --- | --- | --- |
| 1 | Required-volume candidate scan composition | `22bc1734a7a6ce0c875945d498bf24ca702e9a026f4bb7032cdc8eeed73e6986` | proofs `charge_volume_object` (contract), `record_volume_candidate` (contract), `scan_required_volume_object` (contract), `volume_scan_ordered_fold_refines_candidate_summary` (lemma); tests `verified::reader_volume_scan::tests::volume_scan_charges_before_matching_and_rejects_a_second_candidate`, `verified::reader_volume_scan::tests::composed_volume_scan_step_covers_order_charge_and_candidate_outcomes`, `missing_corrupt_and_ambiguous_objects_fail_explicitly`, `official_reversed_object_order_preserves_manifest_descriptor_projection` | Hosted gates remain pending |
| 2 | PARSE-ENV-019 unsigned encrypted data-volume rejection | `0d556df683d74b312de34983ad479773181084fc530e2ac7ef57e755f8ab7cd7` | test `signer_policy_rejects_integrity_valid_unsigned_symmetric_full_volume` (native attendance; no proof symbols) | Hosted gates remain pending |
| 3 | PARSE-ENV-008 RSA PKESKv3 recipient compatibility | `69b862b4775eb420880da2ec6a8d332b51936f809f550d84d715e08c7a77008e` | test `public_rsa2048_pkesk_full_snapshot_matches_official_oracle` (native attendance; no proof symbols) | Hosted checks remain pending |
| 4 | PARSE-ENV-008 AES-128 symmetric payload compatibility | `314798423dee202e877f291ce39b954858e9528b5d35edce19107b8f16567ea4` | test `public_aes128_symmetric_full_snapshot_matches_official_oracle` (native attendance; no proof symbols) | Hosted checks remain pending |
| 5 | PARSE-ENV-018 signed-manifest signer rejection before volume access | `bd449ed17c1dc507297cfb29c194d6b478ee643efabb0d7cde7f5e819653d1b8` | test `public_signed_manifest_signer_rejection_precedes_volume_open` (native attendance; no proof symbols) | Hosted checks remain pending |
| 6 | PARSE-ENV-008 official Ed25519 signing-subkey compatibility | `450797a2c83bc6a0a99533fa85e19785673f1f515c70a6c3a3a3787f104d6fb3` | test `public_ed25519_signing_subkey_full_snapshot_records_primary_and_component` (native attendance; no proof symbols) | Hosted checks remain pending |
| 7 | PARSE-ENV-013 expired historical signer | `f97939d0ca0c7c95aeb415f19934018c5c4c7c9fa2859eca5351b856ba9c0d26` | test `public_expired_primary_signature_remains_authorized_offline` (native attendance; no proof symbols) | Hosted checks remain pending |
| 8 | PARSE-ENV-008 AES-192 symmetric payload compatibility | `affd61e1c3f7588425c7df53d1636cf193709cc0d703dc3a75d6fdb73722cbf3` | test `public_aes192_symmetric_full_snapshot_matches_official_oracle` (native attendance; no proof symbols) | Hosted Linux/Pages remain pending |

### `PARSE-NAME-001` reverse-success scopes (7)

None of these milestone texts record a local source SHA-256; each records full
local `cargo xtask ci` passing only.

| # | Milestone / requirement | Local source receipt (SHA-256) | Required test/proof symbols | Outstanding gate |
| --- | --- | --- | --- | --- |
| 9 | `PARSE-NAME-001` short IncrementalVolume reverse-success | none recorded | proofs `short_incremental_volume_body` (contract), `short_incremental_volume_raw_body_concrete_witness` (lemma); test `names::tests::short_incremental_volume_body_raw_result_matrix` | Hosted Linux/Pages remain pending |
| 10 | `PARSE-NAME-001` long FullManifest reverse-success | none recorded | proofs `long_full_manifest_body` (contract), `long_full_manifest_raw_body_concrete_witness` (lemma); test `names::tests::long_full_manifest_body_raw_result_matrix` | Hosted Linux assurance and Pages remain pending |
| 11 | `PARSE-NAME-001` long FullSignatures reverse-success | none recorded | proofs `long_full_signatures_body` (contract), `long_full_signatures_raw_body_concrete_witness` (lemma); test `names::tests::long_full_signatures_body_raw_result_matrix` | Hosted Linux assurance and Pages remain pending |
| 12 | `PARSE-NAME-001` long IncrementalManifest reverse-success | none recorded | proofs `long_incremental_manifest_body` (contract), `long_incremental_manifest_raw_body_concrete_witness` (lemma), `canonical_epoch_one_timestamp_model_witness` (lemma); test `names::tests::long_incremental_manifest_body_raw_result_matrix` | Hosted Linux assurance and Pages remain pending |
| 13 | `PARSE-NAME-001` long IncrementalSignatures reverse-success | none recorded | proofs `long_incremental_signatures_body` (contract), `long_incremental_signatures_raw_body_concrete_witness` (lemma), `canonical_epoch_one_timestamp_model_witness` (lemma); tests `names::tests::long_incremental_signatures_body_raw_result_matrix`, `names::tests::long_incremental_signatures_body_exact_error_edge_matrix` | Hosted Linux assurance and Pages remain pending |
| 14 | `PARSE-NAME-001` long IncrementalVolume reverse-success | none recorded | proofs `long_incremental_volume_body` (contract), `long_incremental_volume_raw_body_concrete_witness` (lemma), `canonical_epoch_one_timestamp_model_witness` (lemma); tests `names::tests::long_incremental_volume_body_raw_result_matrix`, `names::tests::long_incremental_volume_body_exact_error_edge_matrix` | Hosted Linux assurance and Pages remain pending |
| 15 | `PARSE-NAME-001` long FullVolume reverse-success | none recorded | proofs `long_full_volume_body` (contract), `long_full_volume_raw_body_concrete_witness` (lemma), `canonical_epoch_zero_timestamp_model_witness` (lemma); tests `names::tests::long_full_volume_body_raw_result_matrix`, `names::tests::long_full_volume_body_exact_error_edge_matrix` | Hosted Linux assurance and Pages remain pending |

### Public `parse_name` matrices (3)

| # | Milestone / requirement | Local source receipt (SHA-256) | Required test/proof symbols | Outstanding gate |
| --- | --- | --- | --- | --- |
| 16 | Public `parse_name` configured-prefix matrix | none recorded | tests `public_parse_name_matches_all_configured_prefix_rows`, `public_parse_name_rejects_one_byte_global_and_kind_prefix_near_misses` (`crates/core/tests/names.rs`; no assurance.toml milestone/proof entry) | Hosted Linux assurance and Duvet Pages remain pending |
| 17 | Public `parse_name` malformed-routing matrix | none recorded | test `public_parse_name_malformed_routing_matrix` (`crates/core/tests/names.rs`; no assurance.toml milestone/proof entry) | Hosted Linux assurance and Duvet Pages remain pending |
| 18 | Public non-UTF-8 prefix matrix | none recorded | tests `public_parse_name_accepts_non_utf8_configured_prefixes`, `public_parse_name_rejects_non_utf8_prefix_near_misses` (`crates/core/tests/names.rs`; no assurance.toml milestone/proof entry) | Hosted Linux assurance and Duvet Pages remain pending |

### Reader partial / unsupported-PKCS#7 exclusions (20)

None of these milestone texts record a local source SHA-256; each records full
local `cargo xtask ci` (or pinned local CI) passing only. Each test is declared
under the `reader-orchestration` milestone, which carries no proof symbols.

| # | Milestone / requirement | Local source receipt (SHA-256) | Required test/proof symbols | Outstanding gate |
| --- | --- | --- | --- | --- |
| 19 | Official plain reader partial-volume exclusion | none recorded | test `official_partial_full_volume_is_visible_but_cannot_satisfy_required_volume` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 20 | Official plain partial-full-manifest exclusion | none recorded | test `official_partial_full_manifest_remains_visible_but_is_not_a_chain_anchor` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 21 | Official plain partial first-incremental volume exclusion | none recorded | test `official_partial_first_incremental_volume_is_visible_but_cannot_satisfy_required_volume` (`reader-orchestration`; no proof symbols) | Hosted Linux/Pages remain pending |
| 22 | Official plain partial first-incremental volume 2 exclusion | none recorded | test `official_partial_first_incremental_volume_two_is_visible_but_cannot_satisfy_volume_two` (`reader-orchestration`; no proof symbols) | Hosted Linux/Pages remain pending |
| 23 | Combined partial/PKCS#7 first-incremental volume 2 diagnostic | none recorded | test `official_partial_pkcs7_first_incremental_volume_two_is_visible_but_cannot_satisfy_volume_two` (`reader-orchestration`; no proof symbols) | Hosted Linux/Pages remain pending |
| 24 | Official plain partial-first-incremental-manifest exclusion | none recorded | test `official_partial_first_incremental_manifest_leaves_missing_chain_transition` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 25 | Official plain unsupported-PKCS#7 manifest exclusion | none recorded | test `official_pkcs7_full_manifest_is_visible_but_cannot_be_a_chain_anchor` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 26 | Official plain unsupported-PKCS#7 full-volume exclusion | none recorded | test `official_pkcs7_full_volume_is_visible_but_cannot_satisfy_volume_two` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 27 | Official plain unsupported-PKCS#7 first-incremental-volume exclusion | none recorded | test `official_pkcs7_first_incremental_volume_is_visible_but_cannot_satisfy_volume_one` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance/Pages remain pending |
| 28 | Official plain unsupported-PKCS#7 first-incremental volume 2 exclusion | none recorded | test `official_pkcs7_first_incremental_volume_two_is_visible_but_cannot_satisfy_volume_two` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 29 | Official plain unsupported-PKCS#7 final-incremental-volume exclusion | none recorded | test `official_pkcs7_final_incremental_volume_preserves_prior_snapshot_and_reports_missing_final` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 30 | Official plain unsupported-PKCS#7 final-incremental-manifest exclusion | none recorded | test `official_pkcs7_final_incremental_manifest_is_visible_but_leaves_missing_transition` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance/Pages remain pending |
| 31 | Official plain unsupported-PKCS#7 full-signature archive acceptance | none recorded | test `official_pkcs7_full_signatures_archive_preserves_plain_snapshot_and_required_open_set` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 32 | Official plain unsupported-PKCS#7 first-incremental signature archive | none recorded | test `official_pkcs7_first_incremental_signature_archive_preserves_plain_snapshot_and_required_open_set` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 33 | Official plain unsupported-PKCS#7 final-incremental signature archive | none recorded | test `official_pkcs7_final_incremental_signature_archive_preserves_plain_snapshot_and_required_open_set` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 34 | Official plain partial first-incremental signature archive | none recorded | test `official_partial_first_incremental_signature_archive_preserves_plain_snapshot_and_required_open_set` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 35 | Official plain partial full-signature archive | none recorded | test `official_partial_full_signature_archive_preserves_plain_snapshot_and_required_open_set` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 36 | Official plain partial final-incremental signature archive | none recorded | test `official_partial_final_incremental_signature_archive_preserves_plain_snapshot_and_required_open_set` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 37 | Official plain partial final-incremental manifest | none recorded | test `official_partial_final_incremental_manifest_preserves_prior_snapshot_and_reports_missing_final` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |
| 38 | Official plain partial final-incremental volume | none recorded | test `official_partial_final_incremental_volume_preserves_prior_snapshot_and_reports_missing_final` (`reader-orchestration`; no proof symbols) | Hosted Linux assurance and Duvet Pages remain pending |

## Not outstanding (already reconciled or non-hosted gate)

These `- [ ]` items are **not** part of the outstanding-hosted inventory, because
their remaining gate is not hosted Linux assurance / Duvet publication.

- **Prove repository orchestration controller contracts and complete resource
  accounting** — already carries hosted Linux assurance and Duvet Pages evidence
  in [run 42181068479](https://github.com/ajrudzitis/duplinaut/actions/runs/42181068479)
  for its identity/selected-set slices; the open items are proof scope (iterator
  semantics, cancellation timing, complete resource accounting).
- **Complete filename, manifest, tar, signature, delta, and multipart parsers** —
  outstanding work is parser/controller proof refinement, not hosted evidence.
- **Complete verified snapshot indexing and native Linux restoration** — open
  items are ordered-map/state/resource/syscall/filesystem-controller proofs.
- **Validate S3 with a live service and complete-reader consistency integration**
  — the offline harness already passed hosted assurance and Duvet Pages in
  [run 42366805281](https://github.com/ajrudzitis/duplinaut/actions/runs/42366805281);
  the outstanding gate is an external live bucket/account, not hosted CI.
- **Resolve input-PTY hangup handling** (issue #2), **Complete restoration and
  frontend controller assurance / live S3 frontend acceptance**, and **Pass the
  supported official-producer compatibility matrix** — future workstreams or
  deferred scope, not pending hosted evidence.

## Documentation anomaly to resolve in the later review stage

One `- [x]` milestone in [`docs/milestone-history.md`](../milestone-history.md)
still contains the pending-hosted phrase, an inconsistency to resolve when the
hosted runs are reconciled (it is **not** flipped here):

- **Official plain unsupported-PKCS#7 first-incremental-manifest exclusion** is
  marked `[x]` but its text still reads "Hosted Linux assurance and Duvet Pages
  remain pending." The hosted run link is absent. This row should be reconciled
  (link a hosted run, or correct the checkbox/text) in the later hosted-run step.
