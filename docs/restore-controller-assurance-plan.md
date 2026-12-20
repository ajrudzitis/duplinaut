# Restoration and frontend controller assurance plan (workstream 7)

This records the five project-owned assurance slices for issue #8. Each row
links the production entry points to proved transitions, native regressions,
and the external facts those checks rely on. The acceptance receipts at the
end identify the revisions they cover.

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

| # | Slice | Requirement IDs | Production composition and proof evidence | Native acceptance and external boundary |
| --- | --- | --- | --- | --- |
| 1 | Selection and frozen request | RESTORE-001/005, RESTORE-UI-002/003/004/006/011 | `RestorePlan::build` delegates to `build_selection` (exact borrowed ordered selection, ancestors, deduplication, admission and error precedence). `restore_flow::prepare` builds a `Frozen` request. `confirm_preview` moves the same owned preview into the execution branch. `execute` rebuilds the plan from that request and checks its preview summary before calling the backend. | Whole-build, selection and official-oracle tests cover selection. Preview and selective multi-root PTY tests cover frozen inputs and summary. Snapshot iteration, lookup, type classification and allocation are native facts. |
| 2 | Traversal and parent-FD provenance | RESTORE-003/009/010/011/012/013/025 | `prepare` resolves the parent by original components among earlier nodes. `populate` uses `linux-populate-parent-slot` to borrow exactly the occupied `dirs[parent]` slot with `parent < position`. A directory is installed at its own position after its relative open. `Forward::create` arms the proved journal before charging work and calling the creation hook/syscall. | `concurrent_destination_and_parent_path_changes_preserve_anchored_semantics`, `before_create_hook_failure_cleans_possibly_created_entry`, and `attempted_descendant_side_effect_errors_cleanup_but_outer_uncertainty_is_untouched` cover the native wiring. The native controller supplies slot-installation and syscall facts. |
| 3 | Work, fidelity, and cleanup | RESTORE-012–019/022/023 | `restore_preflight` reserves cleanup work. The chunk helpers track committed writes and `linux-completed-write-size` requires both committed bytes and observed size to equal the plan. Reverse finalization uses the cursor/fold checkpoint with root last. `cleanup_schedule_bound` and `admit_cleanup_attempt` bound journal-driven calls. | `reserved_work_composes_writes_size_finalization_and_cleanup` traces the native operation sequence, including failed admission, short/interrupted writes, size mismatch and cleanup after reverse finalization. The named-user ACL case runs with an effective UID and named ACL UID mapped in Linux. Kernel metadata and filesystem effects are external facts. |
| 4 | Publication and cancellation | RESTORE-006/020/021/023/026/027 | `restore_with` uses the proved one-shot publication attempt and cleanup authority. Observed rename success wins a cancellation race and permits empty-wrapper cleanup. Observed rename error yields indeterminate publication. | Late-create, late-rename, cancellation-race and existing-destination tests exercise both profiles. Namespace effects are supplied by the filesystem. |
| 5 | Frontend operation controller | RESTORE-UI-004–010/012/014 | Worker dispatch proves single-active, increasing IDs and matching-only retirement. `confirm_preview` consumes exact acknowledgment and moves the unchanged payload once. `invalidate_preview` drops the payload and clears acknowledgment. `retry_after_result` rejects unavailable outcomes. `worker::finish` uses `retain_restore_result` during drain before join and reporting. | Browser, worker and PTY tests cover abandonment, retry lockout, cancellation, full-queue drain and typed result reporting on controlled output failures. Terminal input, channel delivery and thread join remain external facts. |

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

**Trusted native boundary.** The small closures in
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

**Status.** `restore-selection` remains proved and gated for whole-build
selection. Slice 5 supplies the frozen-preview handoff. Native tests cover the
adapter from the retained request through plan reconstruction and summary check.

### Slice 2 — Traversal and parent-FD provenance

`prepare` validates original path components and directory parents,
then resolves each non-root path's parent among the entries already admitted
to the node list. Slot zero belongs to the root. The creation loop uses
`position = i + 1`. `population_parent` accepts only a strictly earlier,
populated slot and returns the exact value borrowed from it. The root slot
is filled before traversal. The directory branch installs the FD returned by
the relative, no-follow open into its own slot and initializes it before
continuing. These native assignments establish the provenance of the table
the contract reads.

`populate` still ticks before resolving the parent. `Forward::create`
updates the node's journal before the budget tick and syscall attempt, marks
observed success before the after-hook, and leaves attempted entries visible
to cleanup. The existing tests cover late errors and replacement of the
original parent path. The proof covers the table read and the journal
transitions. Native source and tests establish the order of table writes,
budget checks and syscalls.

### Slice 3 — Work, fidelity, and cleanup composition

`prepare` checks admission before staging. `populate` selects a bounded
chunk, commits observed positive progress within the selected slice, and
retries interrupted writes under the existing forward budget. It passes the
final committed offset to `completed_file_size_matches`, which requires the
offset and the observed `fstat` size to agree with the plan. The reverse
directory loop still interleaves ticks, `finish_fd`, and cursor transitions,
ending with root finalization. Before publication, a handled failure passes
the journal and retained directories to `cleanup_schedule_bound`. Each
cleanup action independently consumes an admitted attempt before its hook
or syscall.

The registered regression
`reserved_work_composes_writes_size_finalization_and_cleanup` runs this
sequence through the native backend. It rejects an insufficient cleanup
reservation before staging, observes interrupted and short writes followed
by size verification and reverse finalization, injects a reported write
without file data to exercise size rejection, and fails the receipt stat
after root finalization to check the exact admitted cleanup attempts.
Existing limit, time, ACL and cleanup-fault tests provide additional
native coverage.

The ACL test installs a real named-user default ACL and checks absence on
the published directories and file. The named UID is the effective UID
plus one (1001 when the effective UID is 1000). A namespace mapping only
the effective UID fails setup. Hosted assurance records the actual UID
mapping and requires the exact test to report a pass without a skip.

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

The capacity-one worker and browser retire matching operation IDs only. The
browser arms acknowledgment after the concrete preview is drawn and queued
input drains. The `confirm_preview` contract requires Enter, an owned preview,
and exact acknowledgment. It returns the unchanged preview for dispatch
while clearing both the pending preview slot and acknowledgment. The native
adapter constructs `Command::Execute` from that preview's `Frozen` value.
The worker rebuilds the plan and checks the saved summary.

Snapshot and selection changes and leaving the preview call
`invalidate_preview`, which clears the preview and acknowledgment together.
The destination is fixed at browser entry, so switching destinations requires
a new browser session with empty preview state. An unsuccessful preview or
an abandoned in-flight reply cannot arm a request. `retry_after_result`
admits only a definite unpublished backend result, including when the
browser learns a result is unavailable.

`terminal::interact` closes the worker request path after setting cancellation
and before terminal teardown. `Worker::shutdown` drains the reply queue before
joining. The production drain folds typed outcomes with the verified
`retain_restore_result` transition, so an unavailable observation preserves
a previously retained result. `worker::finish` carries the retained typed
outcome through fallback reporting and controlled shutdown errors.
`closed_requests_are_drained_before_join_even_with_full_reply_queue`,
`injected_event_failure_while_execute_is_held_retains_synthetic_typed_result`,
`active_execute_worker_loss_reports_unavailable_with_escaped_destination`,
and the [active shutdown](tui-active-restore-shutdown-acceptance.md)
and [active output failure](tui-active-restore-output-failure-acceptance.md)
PTY records cover the native order and reporting. Input-PTY hangup (issue #2)
remains deferred.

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

## 5. Gates and acceptance receipts

- `restore-selection` retains `gate = true` and `proved = true` for the
  production whole-build contract and its native selection facts.
- `restore-ui-controller` retains `gate = true` and `proved = true` for the
  production-linked dispatch, acknowledgment, preview, retry and
  result-retention helpers. Browser, worker and terminal integration also
  uses the named native evidence above.
- `linux-restoration` retains `gate = false` and `proved = false`. The
  registered checkpoints and regressions cover bounded project-owned
  transitions. Full native controller and syscall refinement remains deferred.

The prior head `1324eb4` passed hosted Linux assurance. Its PR run logged
2,047 / 3,183 / 1,450 Verus checks with zero errors and a successful
`inherited_acl_is_removed_before_widened_final_permissions` test.
The prior review identified the composition gaps addressed here.
[Linux job log](https://github.com/ajrudzitis/duplinaut/actions/runs/50584371434/job/156084272578) ·
[Prior PR review](https://github.com/ajrudzitis/duplinaut/pull/11#pullrequestreview-6428472973)

The composition commit `88ce55b` passed macOS doctor, fresh no-cheating
verification (2,047 / 3,183 / 1,405 checks, zero errors), Duvet trace,
formatting, strict Clippy, and the core and TUI test run (537 passed, two
ignored). The verification receipt records source SHA-256
`7519f20100cc7e380cfb9046b0e8303ca9301e53c83891de4ce3fd53f5c5b0da`.
The macOS build excludes the Linux-gated modules.

Both push and PR hosted Linux `cargo xtask ci` runs passed for `88ce55b`
with the same source digest.
Verus reported 2,047 / 3,183 / 1,456 checks with zero errors.
`reserved_work_composes_writes_size_finalization_and_cleanup` passed.
The dedicated ACL receipt recorded effective UID 1001, named ACL UID 1002,
and the UID mapping `0 0 4294967295`.
`inherited_acl_is_removed_before_widened_final_permissions` ran by exact
name with one pass, zero failures and zero ignored tests.
[Push Linux job](https://github.com/ajrudzitis/duplinaut/actions/runs/50602626067/job/156140784807) ·
[PR Linux job](https://github.com/ajrudzitis/duplinaut/actions/runs/50602629623/job/156140795004) ·
[PR assurance logs and Duvet reports](https://github.com/ajrudzitis/duplinaut/actions/runs/50602629623/artifacts/17357672251)

Independent review of the updated composition is pending. The workflow
publishes Duvet Pages after a successful push to `main`.
