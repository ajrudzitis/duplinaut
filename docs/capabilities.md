# Supported capabilities and assurance boundaries

This page summarizes what Duplinaut can currently read and restore, what its
evidence establishes, and which components remain trusted. It is a snapshot of
the project state, not a promise of complete duplicity compatibility. Detailed
normative rules and per-checkpoint evidence are in the [requirements](parsing-requirements.md),
[assurance ledger](assurance.toml), and linked implementation records.

## Release compatibility contract (v1.0)

This is the **bounded release compatibility contract, version 1.0** (workstream
2, [issue #3](https://github.com/ajrudzitis/duplinaut/issues/3)). It covers the
checked-in official fixture inventory only. A row claims **full-chain
reconstruction** only where a native oracle comparison passes at all three
recorded backup dates. Historical parser/chain/delta observations and
single-object crypto probes are kept distinct from full-chain reconstruction;
passing one does not promote the other.

- Tested source SHA: `0de8f6a512ba51083ea33999cc4e203021ba6f3a`, with hosted
  Linux assurance in [run 47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908)
  job [`146264128680`](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680)
  (target `ubuntu-24.04`, Rust `1.98.0`).
- Toolchain/target: Rust `1.98.0`; macOS local assurance; hosted Linux assurance
  (run 47707125908 job 146264128680) for the declared matrix, probe, and
  rejection rows. Duvet Pages publication is main-only and remains post-merge.
- Full-chain evidence: the full-chain rows' earlier [run 41835819167](https://github.com/ajrudzitis/duplinaut/actions/runs/41835819167)
  predates this baseline and tested the earlier commit `2535497`. The three-date
  oracle tests are re-run at the tested source SHA in run 47707125908 job
  146264128680, which is the hosted receipt at `0de8f6a512ba51083ea33999cc4e203021ba6f3a`.
  Single-object probe and rejection receipts retain their recorded local source
  identities and are additionally re-run hosted in the same job.
- Independent review of this contract and a dedicated hosted contract run are
  complete: the reviewed contract maps each declared matrix/probe test to its
  fixture and to run 47707125908 job 146264128680 (see the [milestone history](milestone-history.md)).
  Main-only Duvet Pages publication remains post-merge.

The three backup dates are `1700000000`, `1700086400`, and `1700172800`. Every
supported-row oracle comparison preserves raw byte-valued paths, entry kinds,
ordinary modes, file/directory modification times, regular-file sizes and
SHA-256, and symlink targets; the producer documents and honors a
**symlink-mtime exclusion** (`symlink_mtime_ns`), so symlink mtimes are not
asserted.

### Full-chain reconstruction (supported)

| Producer / profile | Supported operation | Fixture / provenance | Exact native test | Platform | Evidence (run / commit) | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| Duplicity 3.0.7 — plain | Full + two-incremental plain gzip chain; native reconstruction of all three dates against `expected.json` (raw paths, kinds, modes, file/dir mtimes, sizes/SHA-256, symlink targets; symlink mtime excluded) | `tests/fixtures/duplicity-3.0.7/plain/` + `expected.json`, `provenance.json` | `original_official_local_objects_reconstruct_all_three_dates_and_restore_plans` (`crates/core/tests/reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908); Duvet Pages main-only post-merge | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680) | **supported** |
| Duplicity 3.0.7 — symmetric OpenPGP | Full + two-incremental symmetric-encrypted chain; three dates; integrity-only evidence (`OpenPgpIntegrity`, no authorized signer) | `tests/fixtures/duplicity-3.0.7/symmetric/` + `expected.json`, `provenance.json`, `test-keys/` | `original_encrypted_chains_reconstruct_each_official_date_with_bounded_evidence` (`crates/core/tests/crypto_reader.rs`, mode `symmetric`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908); Duvet Pages main-only post-merge | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680) | **supported** |
| Duplicity 3.0.7 — public-key OpenPGP | Full + two-incremental recipient-encrypted (cv25519 ECDH) chain; three dates; integrity-only evidence (`OpenPgpIntegrity`, no authorized signer) | `tests/fixtures/duplicity-3.0.7/public-key/` + `expected.json`, `provenance.json`, `test-keys/` | `original_encrypted_chains_reconstruct_each_official_date_with_bounded_evidence` (`crates/core/tests/crypto_reader.rs`, mode `public-key`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908); Duvet Pages main-only post-merge | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680) | **supported** |
| Duplicity 3.0.7 — signed OpenPGP | Full + two-incremental recipient-encrypted-and-signed chain; three dates; configured signer authorization (`OpenPgpAuthorized`) with permitted primary fingerprint `D06847BAC3B117C46BB68BDA6F23173BAD8A7656`, component fingerprints, and certificate metadata | `tests/fixtures/duplicity-3.0.7/signed/` + `expected.json`, `provenance.json`, `test-keys/` | `original_encrypted_chains_reconstruct_each_official_date_with_bounded_evidence` (`crates/core/tests/crypto_reader.rs`, mode `signed`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908); Duvet Pages main-only post-merge | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680) | **supported** |

The symmetric/public-key/signed rows are the recorded 3.0.7 cipher/key profiles
only (AES-256 payload, SEIPDv1+MDC, PKESKv3/SKESKv4, ZLIB, legacy Ed25519
primary / cv25519 recipient). They do not establish a general symmetric,
recipient, or signer algorithm matrix. See the [OpenPGP profile](openpgp-profile.md).

### Historical plain parser/chain/delta observations (not full-chain)

Disposition in this section is stated for **full-chain snapshot reconstruction**,
which is the subject of the release contract. The parser operations named under
"Supported operation" pass native tests but do not constitute a full-chain
reconstruction claim; `tests/fixtures/historical-producers.json` records
`native_reader_verified: false` for every historical profile.

| Producer / profile | Supported operation | Fixture / provenance | Exact native test | Platform | Evidence (run / commit) | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| Duplicity 0.8.23 — standard names | Plain name classification, metadata-only chain planning, delta-payload application, tar scan, manifest parse | `tests/fixtures/duplicity-0.8.23/standard/` + `expected.json`, `provenance.json`, `format-observations.json` | `official_manifest_names_plan_all_plain_producer_profiles` (`chain.rs`), `official_plain_manifests_all_producers` (`manifest.rs`), `historical_official_delta_payloads_restore_independent_source_contents` (`official_delta_matrix.rs`), `all_official_plain_gzip_archives_scan_and_classify` (`tar.rs`), `signatures_from_all_plain_official_producer_corpora` (`signature.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci` | workspace assurance; no dedicated hosted compatibility run recorded | **unsupported/untested** (full-chain); parser/chain/delta observations **supported** |
| Duplicity 0.8.23 — short names | Same scoped parser operations on `.dt.z`/`.st.z` base36 short names | `tests/fixtures/duplicity-0.8.23/short/` + `expected.json`, `provenance.json` | `official_manifest_names_plan_all_plain_producer_profiles`, `official_plain_manifests_all_producers`, `historical_official_delta_payloads_restore_independent_source_contents`, `all_official_plain_gzip_archives_scan_and_classify`, `signatures_from_all_plain_official_producer_corpora` | macOS (Rust 1.98.0) local `cargo xtask ci` | workspace assurance; no dedicated hosted compatibility run recorded | **unsupported/untested** (full-chain); parser/chain/delta observations **supported** |
| Duplicity 0.8.23 — legacy names/timestamps | Same scoped parser operations on legacy UTC timestamps with `_` separator | `tests/fixtures/duplicity-0.8.23/legacy/` + `expected.json`, `provenance.json` | `official_manifest_names_plan_all_plain_producer_profiles`, `official_plain_manifests_all_producers`, `historical_official_delta_payloads_restore_independent_source_contents`, `all_official_plain_gzip_archives_scan_and_classify`, `signatures_from_all_plain_official_producer_corpora` | macOS (Rust 1.98.0) local `cargo xtask ci` | workspace assurance; no dedicated hosted compatibility run recorded | **unsupported/untested** (full-chain); parser/chain/delta observations **supported** |
| Duplicity 2.1.3 — standard names | Same scoped parser operations | `tests/fixtures/duplicity-2.1.3/standard/` + `expected.json`, `provenance.json` | `official_manifest_names_plan_all_plain_producer_profiles`, `official_plain_manifests_all_producers`, `historical_official_delta_payloads_restore_independent_source_contents`, `all_official_plain_gzip_archives_scan_and_classify`, `signatures_from_all_plain_official_producer_corpora` | macOS (Rust 1.98.0) local `cargo xtask ci` | workspace assurance; no dedicated hosted compatibility run recorded | **unsupported/untested** (full-chain); parser/chain/delta observations **supported** |
| Duplicity 3.2.1 — standard names | Same scoped parser operations, including the observed record-aligned zero footer | `tests/fixtures/duplicity-3.2.1/standard/` + `expected.json`, `provenance.json`, `format-observations.json` | `official_manifest_names_plan_all_plain_producer_profiles`, `official_plain_manifests_all_producers`, `historical_official_delta_payloads_restore_independent_source_contents`, `all_official_plain_gzip_archives_scan_and_classify`, `signatures_from_all_plain_official_producer_corpora` | macOS (Rust 1.98.0) local `cargo xtask ci` | workspace assurance; no dedicated hosted compatibility run recorded | **unsupported/untested** (full-chain); parser/chain/delta observations **supported** |

### Single-object crypto probes (probe-only)

Each row is one Full-manifest/one-volume object, not a multi-volume chain. A
probe does not promote the corresponding full-chain cell. Integrity-only probes
record `OpenPgpIntegrity` with no authorized signer; the signing-subkey and
expired-signer probes use configured signer authorization (`OpenPgpAuthorized`).

| Producer / profile | Supported operation | Fixture / provenance | Exact native test | Platform | Evidence (run / commit) | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| Duplicity 3.0.7 — AES-128 symmetric | One Full manifest + one volume; exactly one SKESKv4, zero PKESK, SEIPDv1/MDC, payload cipher ID 7; integrity-only | `tests/fixtures/duplicity-3.0.7/aes128-symmetric/` + `expected.json`, `provenance.json`, `test-keys/` | `public_aes128_symmetric_full_snapshot_matches_official_oracle` (`crates/core/tests/crypto_reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908) | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680); local receipt SHA-256 `314798423dee202e877f291ce39b954858e9528b5d35edce19107b8f16567ea4` | **probe-only** |
| Duplicity 3.0.7 — AES-192 symmetric | One Full manifest + one volume; exactly one SKESKv4, zero PKESK, SEIPDv1/MDC, payload cipher ID 8; integrity-only | `tests/fixtures/duplicity-3.0.7/aes192-symmetric/` + `expected.json`, `provenance.json`, `test-keys/` | `public_aes192_symmetric_full_snapshot_matches_official_oracle` (`crates/core/tests/crypto_reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908) | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680); local receipt SHA-256 `affd61e1c3f7588425c7df53d1636cf193709cc0d703dc3a75d6fdb73722cbf3` | **probe-only** |
| Duplicity 3.0.7 — RSA-2048 PKESKv3 | One Full manifest + one volume; RSA-2048 PKESKv3 recipient, AES-256 payload; integrity-only | `tests/fixtures/duplicity-3.0.7/rsa2048/` + `expected.json`, `provenance.json`, `test-keys/` | `public_rsa2048_pkesk_full_snapshot_matches_official_oracle` (`crates/core/tests/crypto_reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908) | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680); local receipt SHA-256 `69b862b4775eb420880da2ec6a8d332b51936f809f550d84d715e08c7a77008e` | **probe-only** |
| Duplicity 3.0.7 — Ed25519 signing subkey | One Full snapshot; manifest and volume signed by a bound Ed25519 signing subkey; primary-fingerprint authorization records primary + component fingerprints | `tests/fixtures/duplicity-3.0.7/ed25519-signing-subkey/` + `expected.json`, `provenance.json`, `test-keys/` | `public_ed25519_signing_subkey_full_snapshot_records_primary_and_component` (`crates/core/tests/crypto_reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908) | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680); local receipt SHA-256 `450797a2c83bc6a0a99533fa85e19785673f1f515c70a6c3a3a3787f104d6fb3` | **probe-only** |
| Duplicity 3.0.7 — expired historical signer | One Full snapshot signed by a finite-expiry RSA-2048 primary before expiry; offline primary-fingerprint authorization retains expiry metadata without a current-validity decision | `tests/fixtures/duplicity-3.0.7/expired-signer/` + `expected.json`, `provenance.json`, `test-keys/` | `public_expired_primary_signature_remains_authorized_offline` (`crates/core/tests/crypto_reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908) | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680); local receipt SHA-256 `f97939d0ca0c7c95aeb415f19934018c5c4c7c9fa2859eca5351b856ba9c0d26` | **probe-only** |

### Negative and mixed-envelope rejection probes (probe-only)

These adversarial compositions establish signer-policy rejection behavior. They
are rejection regressions, not supported positive profiles; none establishes an
unsigned or mixed-envelope read profile.

| Producer / profile | Rejection observed | Fixture / provenance | Exact native test | Platform | Evidence (run / commit) | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| 3.0.7 — signed manifest + unsigned symmetric volume | Signed control succeeds; the unsigned symmetric-encrypted volume reaches `ReaderError::Assembly(AssemblyError::Crypto(CryptoError::Unsigned))` before tar validation | `tests/fixtures/duplicity-3.0.7/unsigned-data-volume/` + `provenance.json` | `signer_policy_rejects_integrity_valid_unsigned_symmetric_full_volume` (`crates/core/tests/crypto_reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908) | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680); local receipt SHA-256 `0d556df683d74b312de34983ad479773181084fc530e2ac7ef57e755f8ab7cd7` | **probe-only** |
| 3.0.7 — signed full + plain incremental | Signer-required reading rejects the plain incremental object without policy downgrade | `tests/fixtures/duplicity-3.0.7/` signed + plain composition | `signer_policy_rejects_plain_incremental_after_signed_encrypted_full` (`crates/core/tests/crypto_reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; independent review (OpenPGP reader edge-tests ledger); hosted Linux assurance (run 47707125908) | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680) | **probe-only** |
| 3.0.7 — signed full + symmetric-encrypted unsigned incremental | Signer-required reading rejects the symmetric-encrypted unsigned incremental manifest with exact `Unsigned` on the third open | `tests/fixtures/duplicity-3.0.7/` signed + symmetric composition | `signer_policy_rejects_symmetric_encrypted_incremental_after_signed_full` (`crates/core/tests/crypto_reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908); Duvet Pages main-only post-merge | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680) | **probe-only** |
| 3.0.7 — signed full + public-key-encrypted unsigned incremental | Six-object composition retains the signed full and later incremental chain; the first incremental manifest is public-key encrypted and unsigned, and signer-required reading rejects at the exact boundary | `tests/fixtures/duplicity-3.0.7/` signed + public-key composition | `signer_policy_rejects_public_key_incremental_after_signed_full` (`crates/core/tests/crypto_reader.rs`) | macOS (Rust 1.98.0) local `cargo xtask ci`; hosted Linux assurance (run 47707125908); Duvet Pages main-only post-merge | run [47707125908](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908) job [146264128680](https://github.com/ajrudzitis/duplinaut/actions/runs/47707125908/job/146264128680) | **probe-only** |

### Unsupported formats and policies

These are outside the release contract. Each lists its documented public error
category and, where a representative regression actually exists, the exact test.
No CMS/PKCS#7, unauthenticated SED, SEIPDv2, GnuPG AEAD, or unlisted algorithm
is advertised as supported. The SED/SEIPDv2/GnuPG AEAD rows are backed by a
native rejection regression that drives the adapter with a minimal synthetic
encrypted-data container and asserts the concrete `CryptoError::Unsupported`
through the adapter's algorithm/wrapper dispatch (documented in PARSE-ENV-007).
No official SED/SEIPDv2/AEAD fixture exists, and no guaranteed
version-detection or rejection feature is implied beyond that dispatch.

| Format / policy | Public error category | Representative regression | Disposition |
| --- | --- | --- | --- |
| CMS/PKCS#7 (`GPGSM`, `.p7m`) envelopes | Discovery marks the object `DiscoveryStatus::UnsupportedEnvelope`; a required `.p7m` object is not completed evidence, so chain reads fail with a full-manifest anchor rejection (`ReaderError::Chain(ChainError::InvalidAnchor)`), a missing incremental transition (`ReaderError::Chain(ChainError::Missing)`), or a missing volume (`ReaderError::MissingVolume { number }`). No CMS decoding is attempted | `official_unsupported_semantic_duplicate_preserves_plain_snapshot_and_required_open_set` (hosted run [42364598270](https://github.com/ajrudzitis/duplinaut/actions/runs/42364598270)); `official_pkcs7_full_manifest_is_visible_but_cannot_be_a_chain_anchor` asserts `InvalidAnchor`, `official_pkcs7_first_incremental_manifest_is_visible_but_leaves_missing_transition` and `official_pkcs7_final_incremental_manifest_is_visible_but_leaves_missing_transition` assert `Chain(ChainError::Missing)`, and the `.p7m` volume/archive suite covers `MissingVolume` and per-object-kind visibility | **unsupported/untested** |
| Unauthenticated SED (OpenPGP tag 9) | `ReaderError::Crypto(CryptoError::Unsupported)` via the adapter wrapper dispatch (PARSE-ENV-007); never a weaker decryption fallback | `unauthenticated_sed_seipdv2_and_gnupg_aead_are_rejected_as_unsupported` (`crates/core/src/openpgp/adversarial_tests.rs`) asserts `CryptoError::Unsupported` for a minimal synthetic tag-9 container; no official SED fixture | **unsupported/untested** |
| SEIPDv2 (tag 18 version 2) | `ReaderError::Crypto(CryptoError::Unsupported)` (PARSE-ENV-007) | `unauthenticated_sed_seipdv2_and_gnupg_aead_are_rejected_as_unsupported` (`crates/core/src/openpgp/adversarial_tests.rs`) asserts `CryptoError::Unsupported` for a minimal synthetic tag-18 version-2 container; no official SEIPDv2 fixture | **unsupported/untested** |
| Proprietary GnuPG AEAD (tag 20) | `ReaderError::Crypto(CryptoError::Unsupported)` (PARSE-ENV-007) | `unauthenticated_sed_seipdv2_and_gnupg_aead_are_rejected_as_unsupported` (`crates/core/src/openpgp/adversarial_tests.rs`) asserts `CryptoError::Unsupported` for a minimal synthetic tag-20 container; no official GnuPG AEAD fixture | **unsupported/untested** |
| Unlisted key/session/hash algorithms (DSA, ElGamal, other curves, SHA1/MD5 signatures, v2/v3/v5/v6 keys, PQC) | `ReaderError::Crypto(CryptoError::Unsupported)` (PARSE-ENV-008) | `public_crypto_reader_rejects_unsupported_pkesk_algorithm_without_snapshot` (mutates the v3 PKESK algorithm octet to unsupported value 99; returns `CryptoError::Unsupported` with no snapshot) | **unsupported/untested** |

The precise configurable resource defaults and format requirements are specified
in [parsing-requirements.md](parsing-requirements.md). Exceeding a configured
limit is an error; the defaults are not a guarantee that every historical
repository fits them.

## Available capabilities

| Area | Current capability | Limits and status |
| --- | --- | --- |
| Sources | Read-only local archives and read-only S3 objects; source identity and conditional-read checks are supported | Live S3 service validation and complete-reader consistency testing remain open; no bucket writes |
| History | Discover catalog metadata, plan full-plus-incremental chains, browse snapshots, select byte-valued paths, and build restore plans | Controller/resource proofs remain incomplete; unsupported entries can be shown where metadata permits but cannot be restored |
| Producer evidence | The checked-in producer/profile rows and their evidence levels are listed in the contract above; full-chain snapshot claims are limited to the four 3.0.7 rows | Fixture presence or producer-side restore is not by itself evidence that this reader can reconstruct that profile |
| Containers and deltas | Bounded plain/gzip envelopes, manifests, tar records, signatures, librsync signatures/deltas, and ordered multipart assembly have implementations and official-fixture tests | Full parser/controller proofs, some historical forms, footer-bearing replay, and additional multipart cases remain open; check the requirement ledger for each format |
| OpenPGP | Native reader composition for the three recorded duplicity 3.0.7 OpenPGP full-chain rows (symmetric, public-key, signed), plus the specifically listed one-object probes | The probes do not establish equivalent full-chain compatibility. Uses the pinned rPGP adapter; SEIPDv2, GnuPG AEAD, unauthenticated SED, CMS/GPGSM `.p7m`, unlisted algorithms, and complete-reader proof are not supported claims. See [profile and boundary](openpgp-profile.md) |
| Restoration | Linux native restoration of selected regular files, directories, and symlinks, with supported ordinary permissions and modification times; publication uses private staging and no-replace rename | Other operating systems, ownership, special files, ACL/xattr fidelity, hard links, crash recovery/durability, and hostile same-UID or privileged writers are outside the contract. The full filesystem controller is not formally proved. See [Linux profile](restore-linux.md) |
| Terminal UI | Accepted bounded browsing/restoration experience: local/S3 history, snapshot selection, frozen previews, explicit native Linux restoration, and no-echo OpenPGP unlocking for the recorded 3.0.7 profiles; [closeout evidence](../crates/tui/README.md#browsing-and-restoration-closeout) | [Input-PTY hangup](https://github.com/ajrudzitis/duplinaut/issues/2) remains unresolved: no safe cancellation, worker join, or result retention is demonstrated for input loss. Live S3 testing (workstream 4) and controller proofs (workstream 7) remain open. There is no bucket mutation or automatic restore on startup |

## What the evidence means

Duplinaut keeps four kinds of evidence distinct:

1. **Official-producer integration tests** compare native reads/restores with
   original duplicity-produced objects and independent source-tree expectations.
   They establish behavior for the recorded fixtures and exercised profiles.
2. **Verus and Vest verification** establish the contracts of listed bounded
   kernels and Vest parser definitions. A scoped proof does not automatically
   establish its caller, adapter, whole parser, reader controller, or operating
   system interaction.
3. **Independent review** checks the exact candidate source and its verification
   receipt before selected checkpoints are adopted. The [assurance ledger](assurance.toml)
   records accepted scope and open obligations.
4. **Native tests and fault injection** exercise integration and error paths on
   the tested toolchain and host. They do not prove all kernels, filesystems,
   network services, or scheduling behaviors.

Passing a workspace build or tests alone is not a formal verification claim.
The complete core and reader-controller assurance gates remain in progress;
the Linux restoration milestone is explicitly unproved. The pinned Duvet
snapshot and coverage queries track requirement-to-code/test links and prevent
accepted-evidence regressions; traceability is not itself proof of correctness.

## Trusted boundaries

Formal claims cover the particular deterministic algorithms named in the
assurance ledger. These surrounding components are reviewed or tested, but are
not Verus-proved as implementations:

- Rust compiler, standard library, allocator, and generated-code/toolchain
  behavior;
- Vest and Verus frontends, SMT solver, build scripts, and pinned dependencies;
- hash, compression, OpenPGP, and cryptographic primitives, including the
  upstream rPGP packet/decryption/signature implementation;
- AWS SDK, TLS/network stack, remote S3 service, and local source filesystem;
- rustix wrappers, Linux kernel, and filesystem implementation;
- terminal emulator, operating-system event delivery, and process environment.

The project uses explicit limits, typed errors, independent tests, pinned
versions, and source review around these boundaries. None of those measures
turns a trusted dependency or external service into a formally verified
component. See [OpenPGP implementation notes](openpgp-implementation.md),
[Linux implementation notes](restore-linux-implementation.md), and
[GitHub assurance workflow](github-actions.md) for component-level detail.

## Not a backup writer

Duplinaut does not create backups, upload or modify bucket objects, repair
incomplete chains, or claim a general-purpose duplicity replacement. Its goal
is read-only history browsing and carefully bounded restoration of supported
content from available archives.
