# TUI input-PTY hangup acceptance

All four split-PTY cases and full hosted Linux assurance passed for fix
`058964dc9ca2330065ddc23e7182a094f1d170d7`. [branch run 50595713404](https://github.com/ajrudzitis/duplinaut/actions/runs/50595713404) tested that exact
commit. [PR run 50595716649](https://github.com/ajrudzitis/duplinaut/actions/runs/50595716649) also passed. Independent implementation review of the fix is pending.
Duvet Pages publication is recorded after merge.

## Production behavior

The executable checks that stdin and stdout are terminals before starting the
browser. During browsing, Linux polls stdin directly with a zero timeout and
checks for `HUP | ERR | NVAL`. After the input master closes, `tcgetattr` can
return `EIO` on the slave. A second terminal-type check would hide the hangup.

Crossterm 0.29's default Linux mio event source can loop inside a bounded
`event::poll` when a tty read returns EOF. The TUI selects crossterm's bounded
tty event source on Linux. The browser checks stdin at the start of the event
loop and on both sides of the crossterm poll, including the preview and
credential prompt drains. Linux gives those drains a short positive timeout so
the tty event source checks its buffered events as well as the FD.

A detected hangup becomes a terminal event fault. The owned lifecycle cancels
the current operation and closes its request path, attempts raw-mode,
alternate-screen and cursor restoration, then drains replies and joins the
worker. A known typed restore result survives shutdown and is rendered to
stderr. For a definitely unpublished result the report includes the exact
requested parent and leaf. The detector and the split-PTY input-loss tests
are Linux-only. Rustix documents that polling `/dev/tty` is unsupported on macOS.

## Split-PTY evidence

Each test runs an isolated browser child with separate stdin and stdout PTYs,
a stderr pipe, and no controlling terminal. The parent closes only the stdin
master without sending another key. Private bounded IPC markers, deadlines,
and kill/reap cleanup keep each phase observable. The parent verifies the
source fingerprint and the filesystem state for the observed result.

- `scan_cancel::idle_input_hangup_shuts_down_boundedly_without_a_keypress`
  requires bounded exit with a terminal event fault and successful screen and
  cursor restoration. The browser working directory stays empty.
- `scan_cancel::close_only_input_hangup_cancels_scan_and_shuts_down_boundedly`
  holds the first required volume open from the official plain 3.0.7 fixture.
  The gate observes cancellation on the exact scan token, stays held until
  parent release, and returns a typed source cancellation. The completion
  marker follows request closure, reply drain and successful worker join. The
  browser working directory stays empty.
- `restore_cancel_pty::close_only_input_hangup_cancels_held_execute_and_reports_requested_destination`
  holds the real Execute before backend entry. The worker observes cancellation
  on operation 3's token. The gate releases after screen and cursor restoration
  appear on the live stdout PTY. The retained outcome is
  `Unpublished(Cancelled)` with no uncertain staging path. Stderr reports the
  requested destination, and the destination parent stays empty.
- `restore_cancel_pty::close_only_input_hangup_retains_published_execute_result_pending_delivery`
  holds the real `Published` result before sending it to the browser. The input
  hangup cancels the Execute token while the reply is pending. Shutdown drains
  and reports the published receipt, checks its destination and filesystem
  identity, and leaves the published tree intact. The backend's
  `cancellation_rename_race_success_wins_and_wrapper_cleanup_warns` test covers
  cancellation at the rename boundary itself.

### Raw-mode restoration limitation

The child reports its raw-mode restoration result independently of screen and
cursor restoration. The parent's post-hangup `tcgetattr` may return `EIO`, which
is recorded as an observation. When termios is readable, the parent compares
it with the original settings according to the child's `raw_failed` flag.
Other ioctl errors fail the test.

## Verification

The tests trace to [RESTORE-UI-012](parsing-requirements.md#restore-ui-012) and
[RESTORE-UI-014](parsing-requirements.md#restore-ui-014). The published-result
case also traces to [RESTORE-UI-008](parsing-requirements.md#restore-ui-008).
Hosted Linux `cargo xtask ci` runs the TUI suite, including these focused cases.
The macOS checks cover the portable code and test build. The Linux-gated code
requires hosted validation.

The harness deadlines bound the tests. Fatal signals, crashes, cancellation of
blocking syscalls, simultaneous input/output loss, live S3, encrypted
credentials, publication-indeterminate injection and frontend controller
proofs are outside this acceptance.
