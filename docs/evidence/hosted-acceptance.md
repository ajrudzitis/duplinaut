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

## Outstanding hosted evidence — 37 rows

### OpenPGP and reader-composition gates (7)

| # | Milestone / requirement | Local source receipt (SHA-256) | Required test/proof symbols | Outstanding gate |
| --- | --- | --- | --- | --- |
| 1 | Required-volume candidate scan composition | `22bc1734a7a6ce0c875945d498bf24ca702e9a026f4bb7032cdc8eeed73e6986` | `PARSE-GEN-005`, `PARSE-CHAIN-002`; gate `reader-volume-candidate-scan` | Hosted gates remain pending |
| 2 | PARSE-ENV-019 unsigned encrypted data-volume rejection | `0d556df683d74b312de34983ad479773181084fc530e2ac7ef57e755f8ab7cd7` | `PARSE-ENV-019` (ENV-019 trace); gate `openpgp-unsigned-volume-signer-policy` | Hosted gates remain pending |
| 3 | PARSE-ENV-008 RSA PKESKv3 recipient compatibility | `69b862b4775eb420880da2ec6a8d332b51936f809f550d84d715e08c7a77008e` | `PARSE-ENV-008`, `PARSE-STATE-003` (ENV-008/STATE-003); gate `openpgp-rsa-pkesk-compatibility` | Hosted checks remain pending |
| 4 | PARSE-ENV-008 AES-128 symmetric payload compatibility | `314798423dee202e877f291ce39b954858e9528b5d35edce19107b8f16567ea4` | `PARSE-ENV-008`, `PARSE-ENV-009`, `PARSE-ENV-021`, `PARSE-ENV-023`, `PARSE-STATE-003` (ENV-008/009/021/023 + STATE-003); gate `openpgp-aes128-symmetric-compatibility` | Hosted checks remain pending |
| 5 | PARSE-ENV-018 signed-manifest signer rejection before volume access | `bd449ed17c1dc507297cfb29c194d6b478ee643efabb0d7cde7f5e819653d1b8` | `PARSE-ENV-018`; gate `openpgp-manifest-signer-before-volume` | Hosted checks remain pending |
| 6 | PARSE-ENV-008 official Ed25519 signing-subkey compatibility | `450797a2c83bc6a0a99533fa85e19785673f1f515c70a6c3a3a3787f104d6fb3` | `PARSE-ENV-008`; gate `openpgp-signing-subkey-compatibility` | Hosted checks remain pending |
| 7 | PARSE-ENV-013 expired historical signer | `f97939d0ca0c7c95aeb415f19934018c5c4c7c9fa2859eca5351b856ba9c0d26` | `PARSE-ENV-013`; gate `openpgp-expired-historical-signer` | Hosted checks remain pending |

### `PARSE-NAME-001` reverse-success scopes (7)

None of these milestone texts record a local source SHA-256; each records full
local `cargo xtask ci` passing only.

| # | Milestone / requirement | Local source receipt (SHA-256) | Required test/proof symbols | Outstanding gate |
| --- | --- | --- | --- | --- |
| 8 | `PARSE-NAME-001` short IncrementalVolume reverse-success | none recorded | `PARSE-NAME-001`; witness `1.2.10.dt` | Hosted Linux/Pages remain pending |
| 9 | `PARSE-NAME-001` long FullManifest reverse-success | none recorded | `PARSE-NAME-001` (Duvet 71/71); witness `19700101T000000Z.manifest` | Hosted Linux assurance and Pages remain pending |
| 10 | `PARSE-NAME-001` long FullSignatures reverse-success | none recorded | `PARSE-NAME-001` (73/73), `PARSE-NAME-010` (6/6); witness `19700101T000000Z.sigtar` | Hosted Linux assurance and Pages remain pending |
| 11 | `PARSE-NAME-001` long IncrementalManifest reverse-success | none recorded | `PARSE-NAME-001` (Duvet 75/75); witness `19700101T000000Z.to.19700101T000001Z.manifest` | Hosted Linux assurance and Pages remain pending |
| 12 | `PARSE-NAME-001` long IncrementalSignatures reverse-success | none recorded | `PARSE-NAME-001` (Duvet 77/77); witness `19700101T000000Z.to.19700101T000001Z.sigtar` | Hosted Linux assurance and Pages remain pending |
| 13 | `PARSE-NAME-001` long IncrementalVolume reverse-success | none recorded | `PARSE-NAME-001`; witness `19700101T000000Z.to.19700101T000001Z.vol42.difftar` | Hosted Linux assurance and Pages remain pending |
| 14 | `PARSE-NAME-001` long FullVolume reverse-success | none recorded | `PARSE-NAME-001`; witness `19700101T000000Z.vol42.difftar` | Hosted Linux assurance and Pages remain pending |

### Public `parse_name` matrices (3)

| # | Milestone / requirement | Local source receipt (SHA-256) | Required test/proof symbols | Outstanding gate |
| --- | --- | --- | --- | --- |
| 15 | Public `parse_name` configured-prefix matrix | none recorded | `PARSE-NAME-001`, `PARSE-NAME-002` (12 valid + 24 one-byte near misses) | Hosted Linux assurance and Duvet Pages remain pending |
| 16 | Public `parse_name` malformed-routing matrix | none recorded | `PARSE-NAME-001` (12 literal `Err(Malformed)` + one `Ok(None)` control) | Hosted Linux assurance and Duvet Pages remain pending |
| 17 | Public non-UTF-8 prefix matrix | none recorded | `PARSE-NAME-001`, `PARSE-NAME-002`, `PARSE-NAME-009` | Hosted Linux assurance and Duvet Pages remain pending |

### Reader partial / unsupported-PKCS#7 exclusions (20)

None of these milestone texts record a local source SHA-256; each records full
local `cargo xtask ci` (or pinned local CI) passing only.

| # | Milestone / requirement | Local source receipt (SHA-256) | Required test/proof symbols | Outstanding gate |
| --- | --- | --- | --- | --- |
| 18 | Official plain reader partial-volume exclusion | none recorded | `PARSE-NAME-005`, `PARSE-CHAIN-002` | Hosted Linux assurance and Duvet Pages remain pending |
| 19 | Official plain partial-full-manifest exclusion | none recorded | `PARSE-NAME-005`, `PARSE-CHAIN-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 20 | Official plain partial first-incremental volume exclusion | none recorded | `PARSE-NAME-005`, `PARSE-CHAIN-002` | Hosted Linux/Pages remain pending |
| 21 | Official plain partial first-incremental volume 2 exclusion | none recorded | `PARSE-NAME-001`, `PARSE-NAME-005`, `PARSE-CHAIN-002` | Hosted Linux/Pages remain pending |
| 22 | Combined partial/PKCS#7 first-incremental volume 2 diagnostic | none recorded | `PARSE-NAME-001`, `PARSE-NAME-005`, `PARSE-CHAIN-002` | Hosted Linux/Pages remain pending |
| 23 | Official plain partial-first-incremental-manifest exclusion | none recorded | `PARSE-NAME-005`, `PARSE-CHAIN-002` | Hosted Linux assurance and Duvet Pages remain pending |
| 24 | Official plain unsupported-PKCS#7 manifest exclusion | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 25 | Official plain unsupported-PKCS#7 full-volume exclusion | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-002` | Hosted Linux assurance and Duvet Pages remain pending |
| 26 | Official plain unsupported-PKCS#7 first-incremental-volume exclusion | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-002` | Hosted Linux assurance/Pages remain pending |
| 27 | Official plain unsupported-PKCS#7 first-incremental volume 2 exclusion | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-002` | Hosted Linux assurance and Duvet Pages remain pending |
| 28 | Official plain unsupported-PKCS#7 final-incremental-volume exclusion | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-001`, `PARSE-CHAIN-002`, `PARSE-PATH-001`, `ASSURE-TEST-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 29 | Official plain unsupported-PKCS#7 final-incremental-manifest exclusion | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-002` | Hosted Linux assurance/Pages remain pending |
| 30 | Official plain unsupported-PKCS#7 full-signature archive acceptance | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-001`, `PARSE-PATH-001`, `ASSURE-TEST-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 31 | Official plain unsupported-PKCS#7 first-incremental signature archive | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-001`, `PARSE-PATH-001`, `ASSURE-TEST-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 32 | Official plain unsupported-PKCS#7 final-incremental signature archive | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-001`, `PARSE-PATH-001`, `ASSURE-TEST-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 33 | Official plain partial first-incremental signature archive | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-001`, `PARSE-PATH-001`, `ASSURE-TEST-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 34 | Official plain partial full-signature archive | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-001`, `PARSE-PATH-001`, `ASSURE-TEST-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 35 | Official plain partial final-incremental signature archive | none recorded | `PARSE-NAME-001`, `PARSE-CHAIN-001`, `PARSE-PATH-001`, `ASSURE-TEST-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 36 | Official plain partial final-incremental manifest | none recorded | `PARSE-NAME-005`, `PARSE-CHAIN-001`, `PARSE-CHAIN-002`, `PARSE-PATH-001`, `ASSURE-TEST-001` | Hosted Linux assurance and Duvet Pages remain pending |
| 37 | Official plain partial final-incremental volume | none recorded | `PARSE-NAME-005`, `PARSE-CHAIN-001`, `PARSE-CHAIN-002`, `PARSE-PATH-001`, `ASSURE-TEST-001` | Hosted Linux assurance and Duvet Pages remain pending |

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
