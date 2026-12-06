# TUI input-PTY hangup acceptance plan

**Status:** proposed. The production-side detector and split-PTY regressions are
implemented; the portable TUI suite and the pre-existing scan/output-failure
PTY cases pass on macOS, where the two input-hangup tests are Linux-gated and
therefore skipped. Hosted Linux assurance, Duvet Pages publication, and
independent implementation review remain pending.

## Goal and scope

Handle a hung-up input PTY through controlled browser shutdown. Closing the
input PTY master makes the child's stdin report `POLLHUP`; pinned crossterm
0.29 surfaces that hangup as readiness but its `event::read` never returns an
event or error, so the browser previously spun forever instead of failing
through the owned lifecycle. This change detects the hangup directly and lets
the event loop fail through the existing fallible `terminal::interact`
lifecycle: request cancellation, close the worker request path, attempt
terminal-state restoration, drain and join the worker without bounded-channel
deadlock, retain the typed result, and exit through the still-writable output
sink.

This acceptance traces to [RESTORE-UI-012](parsing-requirements.md#restore-ui-012)
(controlled shutdown ordering and result retention) and [RESTORE-UI-014](parsing-requirements.md#restore-ui-014)
(real terminal evidence recorded separately). It complements the accepted
close-only output-failure cases by proving that a closed input PTY, with no
keypress, drives cancellation and controlled shutdown on its own.

## Adopted detector

`terminal::input_tty_hung_up()` polls the stdin terminal directly with
`rustix::event::poll(PollFlags::IN)` and a zero timeout, and returns `true` when
the returned events intersect `HUP | ERR | NVAL`. It does not consume input.
`run_configured` calls it once at the top of each event-loop iteration and
again after `event::poll(...)` reports readiness but before `event::read()`;
either call site returns `Err(io::Error::other("terminal input hung up"))`
through the fallible lifecycle. The non-blocking poll adds no sleep; the
caller's existing bounded `event::poll` still provides the pacing.

The detector is Linux-gated (`#[cfg(target_os = "linux")]`). `poll` reports
`POLLHUP` on Linux tty fds, but per rustix's own documentation it does not work
on fds for `/dev/tty` on macOS, so the detector is not compiled there. rustix's
`select` would be the portable alternative, but it is `unsafe` and the workspace
forbids unsafe code.

## Process and terminal setup

1. Put the parent PTY test and ignored helper in the same `duplicity_tui`
   unit-test binary. Spawn the helper as a separate process so Crossterm's
   process-global terminal state is isolated and test-only worker hooks are
   available. The helper calls `setsid()` and asserts `/dev/tty` is unreachable
   while stdin remains a TTY.
2. Create separate PTYs for stdin and stdout, plus a captured stderr pipe.
   Before spawn, set `FD_CLOEXEC` on both parent master descriptors and on the
   parent's slaves. Keep the input slave and output master/slave alive; close
   only the input master to inject the fault. No key event is written to the
   input PTY.
3. Use the official plain duplicity 3.0.7 fixture, bounded IPC markers,
   deadlines, and the existing source-injected `GatedLocalSource` scan gate for
   the held-scan state.

## Failure sequence and acceptance requirements

### Held read-only scan

1. Drive the production browser through full/target selection and the explicit
   scan confirmation, then wait for the held scan gate to publish
   `gate-entered`. Require the scan token to remain uncancelled.
2. Close only the parent's input PTY master and send no key. The next
   event-loop iteration detects the hangup on stdin and itself requests
   cancellation of the exact held scan token. Require `cancel-observed` while
   the gate remains held, with no key event on the input PTY.
3. Keep the helper alive until the parent releases the gate, then require the
   production browser to return its controlled error. On Linux it downcasts to
   `restore_flow::ShutdownFailure` with a retained terminal event error; require
   `event_failed == true`, and `screen_failed == false` and `cursor_failed ==
   false` because the output PTY remains live. The worker must have been
   cancelled, closed, drained, and joined before the completion marker.
4. Raw-mode restoration may fail independently because the input PTY is hung
   up. Record `raw_failed` separately and require it to be consistent with the
   observed input termios: a recorded fault must not also report restored
   termios, and no recorded fault must observe restored termios.
5. Verify the source fixture fingerprint is unchanged and the browser working
   directory is empty.

### Idle browsing

1. Drive the production browser to the rendered history screen and require the
   child to have entered raw mode, with no completion marker yet published.
2. Close only the input PTY master and send no key. Require the idle browser to
   reach controlled shutdown through the detected hangup, then exit
   successfully (the helper publishes its bounded marker and calls
   `process::exit(0)` to avoid libtest's broken-terminal summary).
3. Require `event_failed == true`, `screen_failed == false`, `cursor_failed ==
   false`, and a `raw_failed` marker consistent with the observed input termios.
4. Verify the source fixture fingerprint is unchanged and the browser working
   directory is empty.

## Duvet and verification

- Duvet-link the two default parent tests (not the ignored helpers) to
  RESTORE-UI-012 and -014. Annotations MUST say that closing stdin alone, with
  no keypress, detects the hangup and drives cancellation and controlled
  shutdown by itself; they MUST NOT claim cancellation latency or interruptible
  syscalls.
- Run the focused Linux PTY cases and full `cargo test -p duplicity-tui` on
  Linux. macOS runs the portable TUI tests; the two input-hangup tests are
  Linux-gated and are skipped there, so a macOS run does not count as this
  Linux-only evidence.
- Run targeted Duvet queries, `cargo xtask trace`, formatting, and strict TUI
  Clippy. Require hosted Linux assurance (`cargo xtask ci`), Duvet Pages
  publication, and independent implementation review before acceptance.

## Exclusions

This test does not cover a held Linux `Execute` (active restore) input hangup,
both stdin and stdout unavailable, fatal signals, crashes, fixed cancellation
latency, syscall interruption, publication races, S3, or encrypted credentials.
The scan gate observes cancellation cooperatively; no fixed cancellation
latency is claimed, and the backend receives the already-cancelled token before
filesystem work begins. The two Linux-gated input-hangup tests were not run
locally (macOS); a held Linux `Execute` input-hangup case and the hosted Linux
assurance / Duvet Pages run are the CI-side follow-up if this is not locally
runnable.

## Checklist

- [x] Implement the production-side `poll`-based stdin hangup detector and wire
      it into both event-loop call sites of the fallible `terminal::interact`
      lifecycle, Linux-gated per the rustix `poll`-on-macOS-tty limitation.
- [x] Add the two split-PTY regressions (idle browsing and held read-only scan)
      closing only the input master, with event-fault, worker
      cancellation/close/drain/join, output-restoration, and raw-mode
      consistency assertions; both are Linux-gated and skipped on macOS.
- [x] Portable macOS `cargo test -p duplicity-tui`, formatting, and strict TUI
      Clippy pass locally; the pre-existing scan/output-failure PTY cases still
      run and pass.
- [ ] Run the two Linux-gated input-hangup tests and full Linux assurance
      (`cargo xtask ci`), and publish Duvet Pages.
- [ ] Independent implementation review accepts the scoped input-loss evidence.
