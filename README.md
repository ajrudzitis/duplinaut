<p align="center">
  <img src="assets/branding/duplinaut-logo.png" width="420" alt="Duplinaut — an astronaut carrying a backup folder">
</p>

```text
 ____  _   _ ____  _     ___ _   _    _    _   _ _____
|  _ \| | | |  _ \| |   |_ _| \ | |  / \  | | | |_   _|
| | | | | | | |_) | |    | ||  \| | / _ \ | | | | | |
| |_| | |_| |  __/| |___ | || |\  |/ ___ \| |_| | | |
|____/ \___/|_|   |_____|___|_| \_/_/   \_\\___/  |_|
```

**Browse history. Recover files. Verify the reader.**

**Duplinaut** is a native Rust reader for browsing duplicity backups and restoring selected files from local archives and S3. It runs without duplicity, GnuPG, or librsync executables; the official application supplies independent test fixtures.

[Capabilities and trust boundaries](docs/capabilities.md) | [Requirements](docs/parsing-requirements.md) | [Assurance progress](docs/README.md) | [Tool setup](tools/README.md) | [Official fixtures](tests/fixtures/README.md)

## Where things stand

**Under construction.** Initial reader kernels work; complete repository browsing, restoration, and the terminal interface are still being built. Passing tests, completed proofs, and independent acceptance are recorded separately.

| Component | Current evidence | Remaining work |
| --- | --- | --- |
| Delta decoding and application | 16 tests; official historical and multipart payloads; 535 focused Verus obligations pass; independent semantic review complete | Complete-core acceptance gate |
| Manifest tokens, manifests and byte paths | Official manifests pass; exact token and path refinements checked; 79 whole-manifest obligations pass, including contextual success/error refinement | Complete-core acceptance and selection-controller proofs |
| Signatures and tar containers | Official archives pass; 54 signature and 37 tar-header/helper focused obligations pass | Complete tar/PAX controller refinement |
| Stored-object envelopes | Stored-byte SHA1/MD5 validation; bounded plain/gzip decoding; official-object integration tests | Reader-controller verification |
| Native OpenPGP reader | Private bounded decoder; borrowed reader policy; ciphertext-bound digest permit; encrypted tar completion; bounded evidence; official three-profile, three-date source oracles; reviewed edge tests; authenticated top-off rejection test; scoped Verus cursor/token proof | Native call order remains source-reviewed; independent review of the new top-off test, reader-controller proof, broader algorithms |
| Storage and S3 | Anchored local reads with change detection; 11 S3 tests using actual SDK HTTP handling; independently reviewed complete-reader late-change, cancellation and three-date restore tests | Live-service integration |
| Assurance tooling | Pinned tools, Duvet baseline, executable failure tests, independent review | Expand gates as components are accepted |
| Chain planning | 17 strict obligations pass for exact selection/errors and descriptor provenance; verified selected-position accessor; six official naming profiles | Complete-core acceptance and standard slice iterator semantics |
| Snapshot reconstruction | Three official backup dates match byte paths, contents and metadata; immutable prior-set delta bases; transactional failures | Controller/resource proofs and chain integration |
| Multipart assembly | Official snapshot/delta source oracles; bounded ordered parts; provisional output and sticky failure tests | Formal refinement and footer-bearing/encrypted queued replay |
| Repository browser and restore | Metadata-only catalog and identity-bound plain/gzip reconstruction; byte-preserving selection and reviewed native Linux publication; official three-date oracles | Frontend publication integration and controller proofs |
| Terminal interface | Local/S3 history and explicit full-scan browsing; byte-safe selection; reviewed worker-owned restore publication; automated official-chain PTY scan/read-only previews; bounded no-echo OpenPGP archive-unlock flow; q-triggered/close-only/both-sinks output-failure cases; manual PTY restore evidence | Credential-flow Duvet Pages publication, input-PTY hangup follow-up, controller proofs, live S3 |

The [parsing requirements](docs/parsing-requirements.md) were written in RFC 2119/8174 language and independently reviewed **before implementation**. Public documentation leads format research; immutable official-source references and producer evidence resolve ambiguities.

Successful pushes to `main` publish the rendered Duvet requirements report. [View the latest Duvet report](https://aleksrudzitis.com/duplinaut/) or open the latest **Publish Duvet report** deployment from the [assurance workflow](.github/workflows/assurance.yml). Pull requests keep the report as a downloadable workflow artifact without publishing a site.

## Built around evidence

Vest DSL definitions produce the parsing code used at runtime. Verus proofs connect that implementation to independently stated format and reconstruction semantics. A [documented direct-combinator fallback](crates/core/README.md#vest-dsl-and-fallback-record) handles a reviewed Vest frontend limitation.

Duvet connects requirement headings to implementation and test evidence. A committed snapshot detects traceability regressions; coverage queries enforce accepted milestones. Formal obligations and successful verification runs are indexed separately in the [assurance ledger](docs/assurance.toml). Annotation counts and proof-function counts do not establish semantic coverage.

Official duplicity 3.0.7 fixtures include full and incremental chains, multipart content, byte paths, metadata changes, deletions, symlinks, and encrypted/signed archives. Source-tree expectations were checked against official restoration. The native OpenPGP reader composition for the recorded 3.0.7 symmetric, public-key and signed profiles is independently accepted; broader historical crypto support and complete-reader formal acceptance remain pending.

Cryptography, compression, hashing, networking, and filesystem operations have explicit trusted adapter boundaries. Their integration tests and contract reviews are distinct from proofs of deterministic core algorithms. Specification, software, and verification agents work separately, with frozen executable handoffs for proof work.

## Workspace

| Crate | Responsibility |
| --- | --- |
| [`duplicity-core`](crates/core) | Byte-preserving parsing, backup history, reconstruction, and restore contracts |
| [`duplicity-s3`](crates/s3) | Read-only S3 access; AWS dependencies stay outside the core |
| [`duplicity-tui`](crates/tui) | Terminal browsing and restoration |
| [`xtask`](xtask) | Generation, verification, traceability, and acceptance checks |

## Development

Start with the [pinned tool setup](tools/README.md), then use:

```sh
cargo xtask doctor       # Check tool and dependency identities
cargo xtask build        # Verify, then build production code
cargo xtask test         # Native tests and official-produced fixtures
cargo xtask trace        # Duvet snapshot and accepted-milestone coverage
cargo xtask ci           # Full acceptance checks
```

`build` verifies by default. Missing tools, stale generated parsers, failed proofs, incomplete required evidence, or unreviewed assumptions fail the gate. The full core proof gate remains in progress; an ordinary Cargo build is a development check and carries no verification claim.

`cargo xtask generate` updates generated parsers for review. `cargo xtask trace-update` explicitly updates the Duvet baseline for review and commit. `cargo xtask producer` regenerates official fixtures with explicit tools and a new output directory, as documented in [the producer guide](tests/producer/README.md).

## Remaining workstreams

The detailed **281-item milestone and evidence history** remains available in [docs/milestone-history.md](docs/milestone-history.md), preserved verbatim. The project has completed and reviewed substantial parser, state, delta, multipart, reader, S3-adapter, OpenPGP, Linux restore, and terminal acceptance slices. The items below describe the remaining outcomes; they do not reopen completed history entries.

### Near-term product and release scope

1. **Finish the browsing and restoration experience.**
   **Status:** Catalog browsing, selection, preview, worker-owned restore publication, and multiple PTY acceptance cases exist. The bounded no-echo OpenPGP credential flow is implemented and its Linux-gated PTY cases pass hosted Linux CI. Interactive fault coverage now covers q-triggered and close-only stdout failure (active restore and read-only scan) and both stdout+stderr unavailable. Input-PTY hangup is tracked as a follow-up rather than accepted coverage: a crossterm/OS trusted boundary (the browser hangs, not errors), so no safe cancellation, worker join, or result retention is demonstrated.
   **Finish condition:** Complete the documented user flows and their required acceptance tests — credential handling and the event-loop failure cases are now implemented and pass hosted CI — record input-PTY hangup as a tracked follow-up, and record Duvet Pages publication and independent review after merge. See [capabilities](docs/capabilities.md), the [TUI crate record](crates/tui/README.md), and [restore interaction](docs/restore-interaction.md).

2. **Publish a bounded compatibility contract.**
   **Status:** Official fixtures and reader tests cover several Duplicity releases and 3.0.7 plain, encrypted, signed, historical-name, and adversarial cases. The broader producer matrix is not complete.
   **Finish condition:** Declare which producer versions and profiles the release supports; provide official fixture/native evidence or explicit rejection behavior for each declared profile. This does not require every cross-product of producer version, filename form, cipher, signature, and volume layout. See [capabilities](docs/capabilities.md), [official fixture records](tests/fixtures/README.md), and the [producer guide](tests/producer/README.md).

### Validation and external prerequisites

3. **Complete hosted validation for locally complete milestones.**
   **Status:** Many items pass local `cargo xtask ci` and independent review, while their history entries still await hosted Linux assurance and/or Duvet Pages results.
   **Finish condition:** Reconcile each locally complete acceptance with successful required hosted jobs and update its evidence record. The current push is awaiting explicit approval to publish intentionally public fixture keys; that approval is an external release prerequisite, not an implementation task. See the [assurance workflow](.github/workflows/assurance.yml) and [milestone history](docs/milestone-history.md).

4. **Run the live S3 acceptance against an approved mirror.**
   **Status:** The offline-safe, default-off harness and its hosted checks pass. No live bucket read has been performed.
   **Finish condition:** Obtain approved read-only credentials, bucket/region/prefix, and the captured object identity inventory; run the opt-in test and record the exact snapshot/open-set result. Credentials and mirror access are external prerequisites. See the [live S3 acceptance plan](docs/live-s3-reader-acceptance.md).

### Longer-horizon assurance gaps

5. **Close the prioritized parser and chain-planning proof gaps.**
   **Status:** Many parser/helper and chain-selection contracts are verified, but complete filename/controller refinement and standard slice-iterator semantics remain open.
   **Finish condition:** Identify the release-critical remaining grammar, error-routing, and chain-planning claims; add bounded accepted gates and pass the full local acceptance suite. The scope is the project-owned contract and adapter, not proof of Vest, Rust standard-library iterator internals, or every conceivable malformed input combination. See the [requirements](docs/parsing-requirements.md), [assurance status](docs/README.md), and [assurance ledger](docs/assurance.toml).

6. **Finish reader orchestration and resource-accounting assurance.**
   **Status:** Source identity, budgets, ordered scanning, cancellation handoffs, and selected-set projections have several verified or tested slices. Complete reader-controller refinement, aggregate accounting, and some backend identity/cancellation guarantees remain open.
   **Finish condition:** Define and accept the remaining project-owned source-to-snapshot invariants, including the required resource and failure/cancellation boundaries, or explicitly retain each external operation as a trusted boundary. Do not infer a global heap or cancellation-latency guarantee from local budget tests. See [reader orchestration](docs/reader-orchestration.md) and the [assurance ledger](docs/assurance.toml).

7. **Complete restoration and frontend controller assurance.**
   **Status:** Native Linux publication and bounded PTY flows are implemented and tested; traversal/fact provenance, parent-FD mapping, syscall/controller refinement, and comprehensive TUI event-loop coverage remain incomplete.
   **Finish condition:** Accept the remaining required restore and frontend controller slices with their native fault/interaction tests and bounded proofs. This is project-level refinement, not proof of the kernel, libc, filesystem implementation, or every platform/filesystem combination. See [Linux restore boundaries](docs/restore-linux.md), the [restore plan](docs/restore-plan.md), [read-only PTY acceptance](docs/tui-readonly-pty-acceptance.md), and [resize acceptance](docs/tui-executable-preview-resize-acceptance.md).

## Scope boundaries

The supported product surface should remain explicit and evidence-backed. Completion does not require a fixture or proof for every combination of format, producer version, crypto profile, platform, filesystem, and UI event. Cryptographic/compression libraries, network backends, OS syscalls, and standard-library collection internals remain documented trusted boundaries unless a specific acceptance promotes a narrower project-owned property into scope.
