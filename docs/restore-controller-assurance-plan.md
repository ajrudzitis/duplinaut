# Restoration and frontend controller assurance plan (workstream 7)

This records the five-slice plan for issue #8 and the closure of the
`restore-selection` whole-build refinement. It maps the slices to production
symbols, independent models, native-fact provenance, proofs, and external
assumptions. Selection's extracted production controller is now proved; the
frozen-request frontend and slices 2–5 retain their separate deferred
whole-controller obligations. Scalar helper proofs do not discharge them.

## 1. Scope and exclusions

The five slices cover the project-owned restoration and frontend controller
surface only. The following are **out of scope for every slice** and are named
again where a slice would otherwise appear to touch them:

- **No new platforms/filesystems.** The Linux profile is `RESTORE-007`'s
  allowlist (`0xef53` ext2/3/4 family, `0x9123683e` Btrfs, `0x58465342` XFS,
  `0x01021994` tmpfs). Native tests exercise the observed ext-family
  `0xef53`; Btrfs/XFS/tmpfs behavior is not tested. Overlay/NFS/CIFS/FUSE stay
  held. The frontend rejects non-Linux restoration as unsupported.
- **No hostile same-UID / privileged writers.** The threat model
  (`docs/restore-linux.md`) excludes processes sharing the effective UID and
  privileged writers; an inode-check-then-rename pair is never claimed race-proof.
- **No crash durability / power loss.** `RESTORE-006`/`RESTORE-023` cleanup is an
  attempt, not secure erasure or crash-proof recovery.
- **No proof of libc, rustix, the kernel, or filesystem implementations.**
  `SRC-LINUX-EXT4`/`SRC-LINUX-VFS` provenance (in `docs/restore-linux.md`) is used
  to justify *conservative uncertainty handling*, not a proof that an errno means
  no namespace change.
- **No live S3.** Live-service validation is workstream 4
  (`docs/live-s3-reader-acceptance.md`); the frontend slices use already
  reconstructed in-memory snapshots.
- **No source ownership / ACL-xattr fidelity / hard links / special files.**
  These are held profiles (`docs/restore-linux.md` "Held follow-up profiles").
- **No input-PTY hangup handling.** Issue #2 is an explicit non-release follow-up
  (no safe cancellation, worker join, or result retention demonstrated for input
  loss). It is deferred, not accepted event-loop coverage.

## 2. Five-slice obligation / evidence table

Status legend: **proved** = already-proved Verus contract/lemma in the ledger
(`docs/assurance.toml`); **tested** = native-tested with named test attendance
and independent review; **deferred** = deferred-with-follow-up (whole-controller
obligation still open); **trusted** = trusted-external (syscall/kernel/filesystem/
terminal boundary, no project proof). Each row is independently reviewable via
its named tests, proof ids, and linked acceptance docs.

| # | Slice | Requirement IDs | Production symbols | Independent model | Native-fact provenance | Existing proof reused | External assumption | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Selection and frozen request | RESTORE-001, RESTORE-005; RESTORE-UI-001, RESTORE-UI-002, RESTORE-UI-003, RESTORE-UI-004, RESTORE-UI-006, RESTORE-UI-010, RESTORE-UI-011 | `crates/core/src/restore_plan.rs` (`RestorePlan::build/from_roots/all`, `RestorePlanLimits`, `RestorePlanError`, `PlannedEntry`); `crates/core/src/path.rs` (`BackupPath`); `crates/tui/src/restore_flow.rs` (`Frozen`, `prepare`, `copy_roots`, `plan`, `summarize`, `Acknowledgment`, `Summary`); `crates/tui/src/browser.rs` (`dispatch_reply`, `preview_enter_transition`, `take_confirmation`, `pressed_key`); `crates/tui/src/cli.rs` (`parse`, `Destination`) | Exact component-sequence root/descendant membership (`path.components().starts_with(root.components()) \|\| root.components().starts_with(path.components())`); required source-directory ancestor closure; single-pass overlap dedup; byte-path identity by borrowed `&BackupPath`/`&SnapshotEntry` (no owned content copy); frozen `Frozen { snapshot, roots, destination, summary }` retained across preview→execute with summary re-check | `restore_plan_preserves_component_paths_and_closes_directory_ancestors`, `restore_plan_rejects_selected_special_types_missing_roots_and_budget_exhaustion`, `restore_plan_distinguishes_byte_paths_and_component_prefix_siblings`; official three-date oracles; PTY `docs/tui-readonly-pty-acceptance.md`, `docs/tui-selective-multi-root-restore-acceptance.md`, `docs/tui-raw-identity-pty-acceptance.md`; acknowledgment/key tests (`only_press_events_change_and_confirm_restore_acknowledgment`, `acknowledgment_is_fixed_ascii_empty_on_reset`); `docs/tui-preview-abandonment-acceptance.md`, `docs/tui-preview-error-acceptance.md` | `PARSE-PATH-001`; component-prefix; `restore-plan-metadata-admission`; `restore-selection-membership` / `-scan-roots`; `restore-selection-whole-build` / `-whole-build-rejection` (`verified/restore_build.rs::build_selection`) | SnapshotState / SnapshotEntry facts, BTreeMap / Ord iteration and lookup, supported-type classification, Vec / allocator and layout remain trusted; the frozen-request frontend still has no whole-controller proof | Whole-build selection refinement **proved**; selection and frozen request **tested**; frozen-request controller refinement **deferred** |
| 2 | Traversal and parent-FD provenance | RESTORE-003, RESTORE-009, RESTORE-010, RESTORE-011, RESTORE-012, RESTORE-013, RESTORE-025 | `crates/core/src/restore_linux.rs` (`restore_with`, `prepare`, `populate`, `init_dir`, `component`, `Forward`, `Journal`, `Node`, `Prepared`) | Each planned entry's `Node.parent` index resolves to exactly the `Prepared.dirs` `OwnedFd` created earlier; every lookup is one nonempty relative component (never a joined path or `AT_FDCWD`); journal `Unattempted → PossiblyCreated → Created` armed before the creation syscall; profile selected before staging | `restore_linux::tests::before_create_hook_failure_cleans_possibly_created_entry`, `attempted_descendant_side_effect_errors_cleanup_but_outer_uncertainty_is_untouched`, `root_profiles_restrictive_descendants_and_preflight_mode_checks`, `concurrent_destination_and_parent_path_changes_preserve_anchored_semantics`; official non-UTF-8 / near-prefix name fixtures; outward/dangling/absolute symlink target tests; parent-path replacement test | `linux-forward-work` (`decrement_forward_work`), `linux-multidimensional-preflight` (`restore_preflight`), `linux-name-metadata-charge`, `linux-streaming-preflight-summary`, `linux-restore-time-validation` | Journal `PossiblyCreated/Created` transition is native-tested (before/after-create hooks), not a registered ledger proof; the full **parent-FD mapping / traversal-fact provenance** refinement is open — `Node.parent → dirs[..]` correctness and "every entry visited exactly once" are not proved | Parent-FD traversal: **tested**; scalar charge/work/time helpers **proved**; fact-provenance and parent-FD mapping **deferred**; syscall safety **trusted** |
| 3 | Work / fidelity / cleanup composition | RESTORE-012, RESTORE-013, RESTORE-014, RESTORE-015, RESTORE-016, RESTORE-017, RESTORE-018, RESTORE-019, RESTORE-022, RESTORE-023 | `crates/core/src/restore_linux.rs` (`populate`, `init_dir`, `finish_fd`, `clear_acl`, `cleanup_call`, `verify`, `times`); `crates/core/src/verified/{restore_write,restore_finalize,restore_file_size,restore_acl,restore_cleanup,restore_budget}.rs` | Chunk-end selection + bounded offset advance (`commit_write_chunk`); reverse finalization cursor (root last); `Option<u64>` size equality; ACL access/default absence evidence gate; cleanup-attempt admission and `2*C` schedule bound | `short_interrupted_zero_writes_and_forward_faults_keep_cleanup_reserved`, `write_offset_transition_rejects_zero_and_out_of_range_progress`, `write_chunk_boundary_never_exceeds_remaining_bytes_or_chunk_limit`, `write_chunk_commit_binds_progress_to_exact_selected_slice`, `fractional_negative_time_is_exact_or_fails_before_publication`, `inherited_acl_is_removed_before_widened_final_permissions`, `cleanup_failures_count_and_continue_without_hiding_original_error`, `exact_creation_fd_payload_cleanup_and_metadata_edges`, `genuinely_empty_tree_has_explicit_policy_root_without_invented_mtime`, `official_three_dates_publish_both_profiles_exact_supported_metadata` | `linux-write-step-commit`/`-offset`/`-chunk-boundary`, `linux-finalization-order`, `linux-regular-file-size-check`, `linux-acl-clear-evidence`, `linux-cleanup-attempt-admission`, `linux-cleanup-reservation-bound`/`-journal-schedule` | Each proof is a **scalar/transition helper**; the composition "reservation → write → size verify → reverse finalize → cleanup schedule" is not proved end-to-end, and syscall truthfulness is trusted | Write/fidelity/cleanup: **tested** (incl. short/Interrupted/zero writes, exact/over limits, time/mode/ACL, cleanup faults); helpers **proved**; whole composition **deferred**; kernel effects **trusted** |
| 4 | Publication and cancellation | RESTORE-006, RESTORE-020, RESTORE-021, RESTORE-023, RESTORE-026, RESTORE-027 | `crates/core/src/restore_linux.rs` (`restore_with`, publication branch, `Receipt`/`Unpublished`/`Indeterminate`/`RestoreOutcome`); `crates/core/src/verified/{restore_publication,restore_publication_attempt,restore_staging}.rs` | One-shot `Ready → Attempted → Published/Indeterminate` attempt; post-attempt cleanup authority (`decide_publication_cleanup`: success → only empty wrapper, error → `Indeterminate`, cancellation ignored); outer-stage `OwnedNamespace/Retry/UncertainCandidate` | `publication_side_effect_errors_never_run_modifying_cleanup`, `cancellation_rename_race_success_wins_and_wrapper_cleanup_warns`, `outer_stage_decision_separates_owned_retry_and_uncertain_results`, `existing_destinations_never_replaced_and_preflight_limits_do_not_stage` | `linux-publication-attempt-once` (`advance_publication_attempt`), `linux-publication-cleanup-authority` (`decide_publication_cleanup`), `linux-outer-stage-decision` (`decide_outer_stage`) | `decide_publication_cleanup` proves the **pure decision**, not that the `NOREPLACE` rename's observed result matches disk truth; existing-destination / racing-creator / late create-or-rename errors are injected at the private `Hooks` boundary (production `Native` hooks are no-ops) | Publication/cancellation: **tested** (injected syscall boundary); decision helpers **proved**; syscall-outcome → disk-state refinement **deferred**; kernel/filesystem **trusted** |
| 5 | Frontend operation controller | RESTORE-UI-004, RESTORE-UI-005, RESTORE-UI-006, RESTORE-UI-007, RESTORE-UI-008, RESTORE-UI-009, RESTORE-UI-010, RESTORE-UI-012, RESTORE-UI-014 | `crates/tui/src/worker.rs` (`Command`, `Reply`, `Worker::{start,send,poll,close,shutdown}`, `finish`); `crates/tui/src/restore_flow.rs` (`execute`, `retry_allowed`, `diagnostics`, `diagnostics_for_request`, `fallback`, `ShutdownFailure`, `drain_pending`, `unavailable`); `crates/tui/src/browser.rs` (`run_configured`, `dispatch_reply`, `preview_enter_transition`, `outcome_transition`); `crates/tui/src/terminal.rs` (`interact`, `TeardownFaults`, `Completion`) | Strictly increasing operation IDs + capacity-one queues → a stale reply cannot finalize the current op; snapshot/roots/destination change clears `Acknowledgment`; exact `restore`+Enter fires one `Command::Execute`; `retry_allowed` = definite `Unpublished` with `uncertain_outer.is_none()` only; cancel→close→drain→join order | `tui-*` acceptance: `tui-restore-retry-lockout-acceptance.md`, `tui-unpublished-retry-acceptance.md`, `tui-unavailable-result-report-acceptance.md`, `tui-active-restore-shutdown-acceptance.md`, `tui-preview-abandonment-acceptance.md`, `tui-preview-error-acceptance.md`, `tui-restore-cancel-pty-acceptance.md`, `tui-restore-success-pty-acceptance.md`, `tui-active-restore-output-failure-acceptance.md`, `tui-close-only-output-failure-acceptance.md`, `tui-both-sinks-output-failure-acceptance.md`, `tui-diagnostic-cap-acceptance.md`, `tui-root-cap-acceptance.md` | `restore-ui-controller`: `frontend-dispatch-begin` / `-reply`; `frontend-acknowledgment` / `-new` / `-clear` / `-arm` / `-input` / `-backspace` / `-ready` / `-no-refire`; `frontend-retry-policy` | The dispatch, acknowledgment and retry helpers are proved; their browser composition and shutdown controller remain unproved; crossterm key delivery, terminal emulator behavior, and `mpsc` channel semantics are trusted | Frontend controller: **tested** (state-machine + real-PTY); dispatch/acknowledgment/retry helpers **proved**; whole-controller state/transition model **deferred**; terminal/key/syscall delivery **trusted** |

## 3. The five slices

### Slice 1 — Selection and frozen request

**Obligations resolved.** `RestorePlan::build` (`crates/core/src/restore_plan.rs`)
already refines exact root/descendant membership through the component-sequence
prefix check, closes required source-directory ancestors, deduplicates overlaps
in a single ordered pass, and retains byte-path identity by borrowing
`&BackupPath` and `&SnapshotEntry` (no display decoding or owned content copy).
Missing roots produce `MissingSelection { index }`; selected unsupported types
produce `Unsupported { path }`; `EmptySelection` and every checked budget
(`max_roots`, `max_state_entries`, `max_entries`, `max_metadata_bytes`,
`max_candidate_checks`) fail before filesystem work — this checkpoint performs no
filesystem operations. The frontend freezes the exact snapshot/roots/destination
into `Frozen` and its `Summary`; `prepare` rebuilds the deterministic plan and
`execute` re-checks `summarize == frozen.summary` before calling the backend.
`Acknowledgment` is a fixed seven-byte word armed only for a successful preview;
snapshot/root/destination change or leaving the preview clears/disarms it
(`browser.rs::dispatch_reply`, `preview_enter_transition`).

**Original gap (precise source evidence).** At baseline
`b81c3c764e197a04c7e422d84179d853d9921016`,
`crates/core/src/restore_plan.rs:79–83` declared `build` without an `ensures`
contract. The missing-root loop (`91–95`), admission/reservation (`99–111`), and
outer state scan (`113–141`) had no refinement tying their composition to the
returned borrowed entries (`142`). The ledger at `docs/assurance.toml:1089–1104`
kept `gate = false` and `proved = false`; its three registered contracts covered
metadata admission, component membership, and the inner root scan only. The
original plan's `proofs = []` statement was stale even at that baseline.

**Whole-build refinement.** `RestorePlan::build` now delegates every selection
branch and both loops to `verified/restore_build.rs::build_selection`.
`restore_plan_selection_model` is a total result model over the ordered source
rows, supported-type facts, optional roots, limits, layout sizes, and allocation
outcome. `selection_fold` specifies the first error in source order. The
executable contract proves equality with that model and independently states
that successful output is exactly the ordered `filter(selected)` of the input.
`selected` uses the existing component-membership model, including ancestors;
`scan_membership` connects the already-proved first-match scan to that predicate.
The ghost origin indices are strictly increasing and identify the exact input
row of each append. `projection_unique` proves that unique source paths imply
unique output paths, even with duplicate or overlapping roots.

Missing roots report the first missing caller index. State/root limits precede
lookup and metadata admission; metadata admission precedes the sole fallible
reservation; root-scan charging precedes supported-type classification; an
unsupported selected entry precedes the selected-entry cap check and append.
The reservation callback's precondition is available only after
`selection_admitted`, so the verified call requires proof of those admissions.
Allocator success/failure is explicitly environmental: the contract uses the
observed allocation result to select the total model's allocation branch.
All other output and error choices are determined by the supplied facts.
`build` itself accepts internal `Some([])` without candidate charges;
`from_roots` retains its existing public `EmptySelection` guard.

**Trusted native boundary (not re-proved).** The small closures in
`RestorePlan::build` supply only `SnapshotState::get`,
`SnapshotEntry::supported_restore_type`, and `Vec::try_reserve_exact`. The
iterator adapter maps `SnapshotState::entries()` to borrowed rows. Their factual
contracts are source-reviewed native obligations: iteration is finite, ordered,
unique, agrees with `len` and lookup, and retains the original path/entry
references; type classification is deterministic; reservation returns an empty
adequately sized vector or fails. The generic proof uses vstd's iterator laws
and Vec model; it does not prove BTreeMap / Ord, snapshot reconstruction,
SnapshotEntry, layout, allocator capacity, or standard containers. No new
`assume` or `external_body` is added. No selection, budgets, output insertion,
or error precedence is delegated to those callbacks. The controller and its
literal native adapters perform no filesystem operations; rejection therefore
precedes backend filesystem work. Destination preservation/publication and the
frontend frozen-request controller remain separate obligations.

**Native boundary regressions.** `verified::restore_build::tests::whole_build_*`
inject reservation failure and observe lookup/reservation/iteration/type-check
attendance, first missing index, exact candidate caps, unsupported-before-entry
cap precedence, borrowed identity, overlap dedup, and empty-state/internal-empty-
root behavior. Existing snapshot and official-oracle regressions remain in the
ledger. These tests supplement the formal controller contract.

**Status.** Whole-build selection refinement is **proved** (`restore-selection`:
`gate = true`, `proved = true`). Frozen-request behavior is native-tested; its
frontend controller refinement remains deferred. Fresh full no-cheating
verification, traceability, native tests and CI are required for acceptance;
this local closure does not claim a hosted Linux run or Duvet Pages publication.

### Slice 2 — Traversal and parent-FD provenance

**Obligations resolved.** `restore_with`/`prepare`/`populate` (`restore_linux.rs`)
retain `OwnedFd` handles for parent, wrapper (if any), root, and every created
directory in `Prepared.dirs`; `Node.parent` indexes that table. Every lookup uses
one original byte component through `component()` (nonempty, not `.`/`..`, no
NUL/slash), with `DIRECTORY | NOFOLLOW | CLOEXEC` directory opens and no
`AT_FDCWD`, joined-path reopening, or `/proc/self/fd` workaround. Profile
selection (`RESTORE-025`) happens before staging. The creation journal arms
`PossiblyCreated` before the syscall and `Created` only on success
(`Forward::create`). Fault injection is the private generic `Hooks` boundary:
`Native` hooks are no-ops in production; test hooks simulate error-after-effect.

**Independent model vs. proof boundary.** The invariants "the FD at
`dirs[node.parent]` is exactly the parent directory created for that entry" and
"each plan entry is visited exactly once, charged before action, and journaled
before its creation syscall" are the *open* traversal/fact-provenance and
parent-FD mapping obligations named in `docs/assurance.toml` (`linux-restoration`
milestone comment: "Traversal/fact provenance, parent-FD mapping and broader
controller/syscall refinement remain open") and in milestone-history item 255.
The scalar charge/work/time helpers are proved; the mapping that ties a proved
charge to a specific `Node`/FD and to a specific syscall is not.

**Status.** Native-tested (fault injection + official non-UTF-8/near-prefix
fixtures, restrictive directories, outward symlink targets, parent-path
replacement, anchored semantics); scalar helpers proved; traversal/fact
provenance and parent-FD mapping deferred; the syscall boundary itself trusted.

### Slice 3 — Work / fidelity / cleanup composition

**Obligations resolved.** `populate`/`init_dir`/`finish_fd`/`clear_acl`/
`cleanup_call` compose reservation (preflight), regular-file write with
short/Interrupted/zero handling, size verification (`file_size_matches`),
reverse finalization (`advance_finalization_cursor`, root last), ACL absence
gating (`record_acl_absence`), and cleanup scheduling (`admit_cleanup_attempt`,
`cleanup_schedule_bound`). Native tests exercise exact/over limits,
negative/fractional timestamps, restrictive modes, inherited named-user/default
ACL clearing, and cleanup faults that continue without hiding the original error.
Every reported warning/uncertain candidate is preserved in `Cleanup`/
`Unpublished.uncertain_outer`.

**Native ACL acceptance.** `docs/restore-linux-implementation.md` records that
the named-user ACL inheritance test requires the effective UID *and* UID 1001 to
be mapped in the test process user namespace: a sandbox mapping only UID 1000
cannot install the ACL and would fail setup, so the exact test must execute
with the necessary UID mappings rather than skip. This is a **native-test
requirement**, not a proof; the slice must keep it non-skipped in hosted Linux
assurance.

**Independent model vs. proof boundary.** Each proof is a single scalar or
transition helper (`commit_write_chunk`, `advance_finalization_cursor`,
`file_size_matches`, `record_acl_absence`, `admit_cleanup_attempt`,
`cleanup_schedule_bound`). None of them proves the whole
"reservation → write → verify size → reverse finalize → schedule cleanup"
sequence, the truthfulness of a write/`fstat`/`chmod` syscall result, or that the
preflight summary accounts for every allocation. That composition is deferred.

**Status.** Native-tested (fault/limits/metadata/ACL/cleanup groups); helpers
proved; whole composition deferred; kernel/filesystem effects trusted.

### Slice 4 — Publication and cancellation

**Obligations resolved.** One-shot no-replace publication is `renameat_with`
with `NOREPLACE` as the linearization point. `advance_publication_attempt`
(`restore_publication_attempt.rs`) proves the `Ready → Attempted →
Published/Indeterminate` one-shot terminal transition. `decide_publication_cleanup`
(`restore_publication.rs`) proves the post-attempt authority: a successful rename
publishes regardless of a racing cancellation request (the `_cancellation_requested`
argument is ignored by design) and grants cleanup only of the now-empty wrapper;
an error yields `Indeterminate` with no modifying cleanup. `decide_outer_stage`
(`restore_staging.rs`) classifies first outer-leaf creation as
`OwnedNamespace`/`Retry`/`UncertainCandidate`.

**Independent model vs. proof boundary.** The injected syscall boundary (the
`Hooks` trait) independently tests existing destination, racing creator, late
create/rename errors, and cleanup-authority decisions:
`publication_side_effect_errors_never_run_modifying_cleanup`,
`cancellation_rename_race_success_wins_and_wrapper_cleanup_warns`,
`outer_stage_decision_separates_owned_retry_and_uncertain_results`,
`existing_destinations_never_replaced_and_preflight_limits_do_not_stage`. These
tests exercise project-owned decisions **conditional on syscall outcomes**, not the kernel
or the filesystem: `SRC-LINUX-EXT4`/`SRC-LINUX-VFS` show a rename can mutate the
namespace and still return a late error, so an errno never authorizes
no-change claims. Production `Native` hooks are no-ops; test hooks synthesize
"error after side effect" only.

**Status.** Native-tested (injected boundary, both profiles); decision helpers
proved; syscall-outcome → disk-state refinement deferred; kernel/filesystem
trusted.

### Slice 5 — Frontend operation controller

**Obligations resolved.** `Worker` (`crates/tui/src/worker.rs`) enforces
capacity-one request/reply queues and strictly increasing operation IDs
(`send` rejects `active.is_some()` or `id <= last`), so a stale reply cannot
finalize the current operation (`browser.rs::dispatch_reply` drops non-matching
IDs). `restore_flow::execute` re-checks the frozen summary; snapshot/roots/
destination changes disarm the acknowledgment; exact `restore`+Enter fires one
`Command::Execute` (`preview_enter_transition`). `retry_allowed` admits only
definite `Unpublished` with `uncertain_outer.is_none()`; published, uncertain,
and unavailable outcomes disable retry. The cancel→close→drain→join order
(`terminal.rs::interact` closes the worker sender before teardown; `Worker::
shutdown` drains replies then joins) covers q-triggered, close-only, and
both-sinks output failures.

**Independent model vs. proof boundary.** `restore-ui-controller` in
`docs/assurance.toml` registers the cross-platform helper contracts used in
production. `frontend_dispatch` proves single-active admission, increasing IDs
and matching-only reply retirement. `frontend_ack` models the arm, seven-byte
buffer and length: input is bounded, readiness requires the exact ASCII word,
clear disarms/empties, and successful confirmation consumes the arm and text so
later Enter/edit transitions cannot refire until rearming. The TUI delegates
its acknowledgment transitions and browser Enter consumption to this model,
retaining its borrowed ASCII `text()` rendering surface. `frontend_retry`
models the three backend outcome kinds plus outer-candidate uncertainty; only
definite Unpublished admits retry. The native Linux adapter maps backend facts
to that model without inspecting the destination. UI-010 trace attendance here
covers outcome classification only; it proves no rendering/escaping property.

The milestone's existing `gate = true` / `proved = true` flags retain this
helper scope. The full state/transition model tying these helpers to browser
snapshot/roots/destination-change disarming, exact Enter-to-Execute dispatch,
unavailable-result retry lockout, cancel/close/drain/join and result retention
is **not proved**. Existing tests are state-machine and real-PTY evidence
(`docs/tui-restore-retry-lockout-acceptance.md`,
`docs/tui-unpublished-retry-acceptance.md`,
`docs/tui-unavailable-result-report-acceptance.md`,
`docs/tui-active-restore-shutdown-acceptance.md`,
`docs/tui-preview-abandonment-acceptance.md`,
`docs/tui-preview-error-acceptance.md`,
`docs/tui-restore-cancel-pty-acceptance.md`, and the q-triggered/close-only/
both-sinks output-failure records). Any specifically missing event-loop case
would be a new test in a later stage, not a claim here. Input-PTY hangup
(issue #2) remains deferred.

**Status.** Dispatch, acknowledgment and retry helper contracts proved;
frontend composition native-tested (state machine + real PTY), whole-controller
model deferred; terminal/key/channel delivery trusted.

## 4. External syscall-adapter / platform / filesystem assumptions

These are **unproved** project boundaries, kept explicit per `RESTORE-024`, and
are the non-release follow-ups this plan does not convert into proofs:

1. **rustix 1.1.5** safe wrappers (`openat`, `renameat_with`, `unlinkat`,
   `chmodat`, `fgetxattr`, `fstatfs`, `futimens`, `utimensat`, `fremovexattr`)
   and `getrandom 0.3.4` — pinned and source-reviewed (`docs/restore-linux.md`
   `DOC-RUSTIX`), not proved. Project code forbids unsafe.
2. **Linux kernel / filesystem implementations** — `SRC-LINUX-EXT4` and
   `SRC-LINUX-VFS` provenance justify conservative `Indeterminate` handling,
   not a proof of no-change-on-error.
3. **Allowlisted filesystem family only** — `RESTORE-007`; native runs exercise
   `0xef53` (ext-family) only; Btrfs/XFS/tmpfs, overlay/NFS/CIFS/FUSE are held.
4. **No hostile same-UID / privileged writers** and no credential change during
   restoration (`docs/restore-linux.md` threat model).
5. **Terminal/key delivery** — crossterm 0.29 key-kind reporting and the terminal
   emulator/OS event delivery are trusted; the profile claims an observed
   acknowledgment sequence, not physical-fresh-key detection.
6. **`mpsc` bounded channels / thread join** — std semantics trusted for the
   cancel/close/drain/join argument; no channel-internals proof.
7. **Standard allocator / Vec / BTreeMap** — pinned allocation and iteration
   remain trusted infrastructure; no global heap proof.

Non-release follow-ups (already tracked, not reopened): input-PTY hangup
(issue #2), live S3 (issue #5/workstream 4), source ownership / ACL-xattr
fidelity / hard links / special files, crash durability/recovery, and the held
overlay/distributed-filesystem and hostile-writer contracts.

## 5. Acceptance gates to be earned

The milestone ids below are real entries in `docs/assurance.toml`. Selection's
whole-build refinement is earned; the other controller gates remain pending.

- **`restore-selection`** — `gate = true`, `proved = true`. The extracted
  production `build_selection` contract discharges the membership/ancestor/
  ordered-dedup/budget/error refinement (slice 1) under the named native
  snapshot/container/type/allocator boundary. The frozen-request frontend
  remains outside this milestone.
- **`linux-restoration`** — currently `gate = false`, `proved = false`; its 17
  registered proofs (`linux-write-*`, `linux-finalization-order`,
  `linux-regular-file-size-check`, `linux-acl-clear-evidence`,
  `linux-cleanup-*`, `linux-publication-*`, `linux-outer-stage-decision`,
  `linux-*-preflight`, `linux-forward-work`, `linux-restore-time-validation`,
  `linux-name-metadata-charge`) are scalar helpers. Earned by adding the missing
  traversal/fact-provenance, parent-FD mapping, and syscall-refinement
  obligations (slices 2–4) and setting `gate = true`, `proved = true`.
- **New `RESTORE-UI-*` milestone** (not yet present) — slice 5 has no ledger
  milestone. Earned by adding a bounded frontend state/transition milestone and
  proving the dispatch/acknowledgment/cancel-close-drain-join/retention model
  against `browser.rs`/`worker.rs`/`restore_flow.rs`.
- **Hosted Linux assurance + Duvet Pages** — every earned slice needs a fresh
  pinned hosted `cargo xtask ci` run plus Duvet publication, and the named-user
  ACL test must execute (UID 1001 mapped) rather than skip.
