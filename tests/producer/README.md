# Official fixture producer

`generate.py` creates deterministic source trees, runs an official duplicity executable for full and two incremental backups, restores every date with official duplicity, and checks its source-tree oracle before copying a complete new fixture directory into place. It also extracts small official delta payloads and inspects container boundaries. It invokes no project reader code.

Run with Python 3.11 or newer and explicitly selected official tools:

```sh
python3 tests/producer/generate.py \
  --duplicity /path/to/official/duplicity \
  --gpg /path/to/gpg \
  --expected-version 3.0.7 \
  --output /tmp/duplicity-reader-new-fixtures
```

Output must not exist. Source trees, caches, private test-agent state, official restored trees, and an encrypted multipart probe use isolated temporary directories. `--plain-only` omits encrypted chains and test-key generation. `--small` also omits the large incompressible plain payloads. Repeat `--producer-option=--option` to pass options to backup and restore; the official executable must actually support them. New-object tracking extracts deltas independently of long/short/legacy object names. Missing tools, wrong producer version, failed backup/restoration, wrong source comparison, or failed container observations fail the command. A GnuPG agent needs permission to create a local socket.

`cargo xtask producer` runs this same recipe. Set `PRODUCER_PYTHON`, `PRODUCER_DUPLICITY`, `PRODUCER_GPG` and `PRODUCER_OUTPUT` explicitly. `PRODUCER_VERSION` defaults to `3.0.7`; `PRODUCER_PROFILE` accepts `full` (default), `plain`, or `small-plain`. The wrapper preserves argument boundaries and never overwrites an existing output. Use the direct Python invocation above for historical producer options.

### PARSE-ENV-019 unsigned data-volume fixture

`tests/producer/compose_env019_unsigned_volume.py` builds the supplemental
`tests/fixtures/duplicity-3.0.7/unsigned-data-volume` test source from the
checked-in signed and symmetric Full outputs. It copies the official
symmetric volume unchanged, verifies that its decrypted tar bytes match the
official signed volume, changes the signed manifest's one stored-volume SHA1,
and re-encrypts and re-signs that manifest with the checked-in synthetic test
key. The resulting signed-manifest/symmetric-volume pair is adversarial test
composition; it was not emitted by one ordinary Duplicity invocation. The
sidecar `provenance.json` records the input and output object hashes, payload
digest comparison, transformation argv, generator hash, and test-key source.
Reader tests load only these checked-in bytes and do not invoke GPG or
Duplicity.

Reproduce the composition with the pinned GnuPG binary recorded in
`tests/fixtures/duplicity-3.0.7/provenance.json`:

```sh
python3 tests/producer/compose_env019_unsigned_volume.py \
  --fixture-root tests/fixtures/duplicity-3.0.7 \
  --gpg /path/from/provenance/bin/gpg \
  --output /tmp/duplicity-reader-env019-unsigned-volume
```

The output directory must not exist. GnuPG uses a private temporary home under
`/tmp`; the credential is the public synthetic test passphrase from
`test-keys/credentials.json`.

### PARSE-ENV-008 RSA-2048 PKESK fixture

`generate_rsa2048.py` creates a fresh isolated GnuPG home, makes a v4
RSA-2048 primary key and encryption-capable RSA-2048 subkey, and runs official
Duplicity 3.0.7 for one encrypted Full backup. It verifies the official restore
against a deterministic source oracle before packaging exactly the Full
manifest and volume 1. The fixture also contains the protected synthetic
secret-key export and its explicitly public test passphrase. Provenance records
the RSA component fingerprints/key IDs, PKESKv3 recipient, payload cipher,
usage-254 AES-128/SHA1 S2K profile, exact object hashes, source oracle and
normalized commands. The fixture test does not invoke either producer or GPG.

Reproduce with the pinned producer tools and a new output directory:

```sh
nix-shell tools/shell.nix --run \
  'python3 tests/producer/generate_rsa2048.py \
    --duplicity /path/to/official/duplicity-3.0.7/bin/duplicity \
    --gpg /path/to/pinned/gnupg/bin/gpg \
    --expected-version 3.0.7 \
    --output /tmp/duplicity-reader-rsa2048'
```

GnuPG uses a private temporary home; its local agent socket must be available.
The checked-in `provenance.json` records the exact tool store paths and command
arguments for the produced fixture.

### PARSE-ENV-008 AES-128 symmetric fixture

`generate_aes128_symmetric.py` creates a deterministic UTF-8-safe source tree,
then runs official Duplicity 3.0.7 with the explicit
`--gpg-options=--cipher-algo=AES128` option for one Full backup and official
restore. Before packaging, it inspects both the manifest and volume 1 with
GnuPG: each must contain SKESKv4 cipher algorithm ID 7, SEIPDv1 with MDC
method 2, and successful `DECRYPTION_INFO 2 7 0`, `DECRYPTION_OKAY`, and
`GOODMDC` evidence. The test uses only the public synthetic message password
and checks the independent restored-source oracle. Runtime tests invoke no
producer or crypto tool.

Reproduce into a new output directory with the pinned tools:

```sh
nix-shell tools/shell.nix --run \
  'python3 tests/producer/generate_aes128_symmetric.py \
    --duplicity /path/to/official/duplicity-3.0.7/bin/duplicity \
    --gpg /path/to/pinned/gnupg/bin/gpg \
    --expected-version 3.0.7 \
    --output /tmp/duplicity-reader-aes128-symmetric'
```

The output directory must not exist. Provenance records exact argv, tool
versions, packet/decryption inspection for each object, object hashes and the
source-identity policy. The synthetic source uses UTF-8-safe path components
so the producer recipe can run on both macOS and Linux.

### PARSE-ENV-008 AES-192 symmetric fixture

`generate_aes192_symmetric.py` creates a deterministic UTF-8-safe source tree,
then runs official Duplicity 3.0.7 with the explicit
`--gpg-options=--cipher-algo=AES192` option for one Full backup and official
restore. Before packaging, it inspects both the manifest and volume 1 with
GnuPG: each must contain exactly one SKESKv4 packet and no PKESK, and must use
SEIPDv1 with MDC method 2. Decryption status must independently report
`DECRYPTION_INFO 2 8 0`, `DECRYPTION_OKAY`, and `GOODMDC`. The test uses only
the public synthetic message password and checks the independent restored-
source oracle. Runtime tests invoke no producer or crypto tool.

Reproduce into a new output directory with the pinned tools:

```sh
nix-shell tools/shell.nix --run \
  'python3 tests/producer/generate_aes192_symmetric.py \
    --duplicity /path/to/official/duplicity-3.0.7/bin/duplicity \
    --gpg /path/to/pinned/gnupg/bin/gpg \
    --expected-version 3.0.7 \
    --output /tmp/duplicity-reader-aes192-symmetric'
```

The output directory must not exist. Provenance records exact argv, tool
versions, packet/decryption inspection for each object, object hashes and the
source-identity policy. The synthetic source uses UTF-8-safe path components
so the producer recipe can run on both macOS and Linux.

### PARSE-ENV-008 Ed25519 signing-subkey fixture

`generate_signing_subkey.py` creates a v4 Ed25519 certification-only primary,
an Ed25519 signing subkey, and a cv25519 encryption subkey in an isolated
GnuPG home. It uses the primary fingerprint as the reader authorization
identity while explicitly selecting the signing-subkey fingerprint for the
Duplicity signing option. GnuPG verifies the exported certificate binding and
its embedded class-0x19 back-signature. Before packaging, the generator
decrypts and verifies the exact Full manifest and volume 1 and requires each
`VALIDSIG` status to report the expected signing-subkey and primary
fingerprints. It also performs an official Duplicity restore against the
independent source oracle. Provenance records tool versions, normalized argv,
key-component identities, binding evidence, both document-signature status
records, object hashes and lengths, and the oracle. Tests consume only the
checked-in artifacts and never call Duplicity or GnuPG.

Reproduce into a new output directory with the pinned producer tools:

```sh
nix-shell -p duplicity gnupg --run \
  'python3 tests/producer/generate_signing_subkey.py \
    --duplicity /path/to/official/duplicity-3.0.7/bin/duplicity \
    --gpg /path/to/pinned/gnupg/bin/gpg \
    --expected-version 3.0.7 \
    --output /tmp/duplicity-reader-signing-subkey'
```

Use the recorded exact tool derivations from fixture provenance when
reproducing the checked-in artifacts. The signing subkey is deliberately
separate from the primary authorization fingerprint and encryption subkey;
this fixture covers only this one Ed25519 signing profile.

### PARSE-ENV-013 expired historical signer fixture

`generate_expired_signer.py` creates a v4 RSA-2048 primary signer with a finite
one-year expiry and a separate RSA-2048 encryption subkey. A checked-in
`gpg_fixed_clock.py` wrapper gives Duplicity's GnuPG calls the fixed November
14, 2023 signing/restore time; the generator hashes the wrapper and records
both object `VALIDSIG` records. It parses the public certificate packets to
associate the key-expiry subpacket with a primary-issued primary self-signature,
cross-checks the primary creation and absolute expiry, and fails unless the
manifest and volume are signed by the primary before expiry. Official restore
under that same historical clock must match the independent source oracle.
The test checks that its own clock is later than the recorded expiry, but does
not pass that time to the reader or infer current validity/revocation. The
producer uses GnuPG's `trust-model=always` only to encrypt to its freshly made
test recipient; the reader's authorization remains the exact caller-supplied
primary fingerprint.

Reproduce into a new output directory with the pinned producer tools:

```sh
nix-shell tools/shell.nix --run \
  'python3 tests/producer/generate_expired_signer.py \
    --duplicity /path/to/official/duplicity-3.0.7/bin/duplicity \
    --gpg /path/to/pinned/gnupg/bin/gpg \
    --expected-version 3.0.7 \
    --output /tmp/duplicity-reader-expired-signer'
```

The output directory must not exist. The generated protected test secret is
for this public fixture only. Runtime tests consume the checked-in artifacts
and never invoke Duplicity, GnuPG, or key lookup.

The checked-in 3.0.7 corpus was produced with:

- Duplicity: `/nix/store/5j4mk0k17j37nh8a7s2pcr5z0vblx73r-duplicity-3.0.7/bin/duplicity`
- Python: `/nix/store/9r02ykx9y35lf4gk6gc30gnag1y8ncp7-python3-3.13.15/bin/python3.13`
- GnuPG: `/nix/store/krh2gxql1h8yx1h4l57vvphaw5wf1wqz-gnupg-2.4.9/bin/gpg`

The exact invoked argv is in fixture provenance. `--volsize 1`, `--current-time`, fresh per-mode archive directories, and explicit GnuPG loopback mode avoid reliance on a user's backup cache or keyring. The test passphrase is intentionally public and recorded with the exported synthetic test keys. The source recipe digest is recorded alongside produced artifacts.

## Compatibility matrix

The matrix below records **producer-side** source/official-restore checks: a row
here means the official duplicity executable produced and restored the corpus,
not that this reader reconstructs it. Reader-side dispositions live in the
[release compatibility contract](../../docs/capabilities.md#release-compatibility-contract-v10):
only the 3.0.7 plain/symmetric/public-key/signed full chains are **supported**
for reconstruction; the historical 0.8.23/2.1.3/3.2.1 corpora are
**parser/chain/delta observations** (full-chain **unsupported/untested**), and
the one-object crypto fixtures are **probe-only**.

| Producer | Actual status | Invocation/profile |
| --- | --- | --- |
| 0.8.23 | Nine snapshots passed source/official restore checks | Small plain standard, `--short-filenames`, and `--old-filenames --time-separator=_` chains |
| 2.1.3 | Three snapshots passed source/official restore checks | Small plain standard chain |
| 3.0.7 | 12 snapshots and encrypted boundary probe passed official reference checks | Recorded Nix-store tools and checked-in corpus |
| 3.2.1 | Three snapshots passed source/official restore checks | Small plain standard chain; observed record-aligned zero footer |

Historical versions require pinned release source and a compatible Python/dependency environment; merely changing the expected version does not acquire or validate that environment. Targeted legacy-name/GNU/PAX variants require additional producer recipes. A completed producer run does not establish native-reader compatibility until the native integration tests and required proofs pass.

## Pinned historical producer builds

PyPI release metadata was inspected on 2026-10-08. All three source distributions were downloaded, verified against these SHA-256 identities, and executed through their original entry points after compiling each release's own unmodified librsync C extension:

| Release metadata | Source-distribution SHA-256 | Published Python constraint | Executed isolated runtime |
| --- | --- | --- | --- |
| [0.8.23](https://pypi.org/project/duplicity/0.8.23/) | `35e0d218bc6569aa99e51795c5b521093af21283af8c4db4f20652e76c20fefd` | `>2.6`, `<4`, excludes 3.0..3.4 | Python 3.12.14; direct extension build avoids obsolete setuptools test commands |
| [2.1.3](https://pypi.org/project/duplicity/2.1.3/) | `678b88c812cbab1a3a1fd34f7f18f86fd48ca9fa8b16bc4c74bbdce14b3a5a00` | `>=3.8`, `<4` | Python 3.12.14; fasteners 0.20 |
| [3.2.1](https://pypi.org/project/duplicity/3.2.1/) | `4284e3d8f0082a85d3dcfa634901532a1087463df7a33ead417670c0d63b9ef5` | `>=3.10`, `<3.15` | Python 3.12.14; local backend, no optional cloud dependencies |

The checked-in `historical-environment.nix` requires Nixpkgs revision `774debe7a0d1b496e35677ad955a1011c6ff74f3`. Its Python 3.12.14 environment supplies future 1.0.0 and fasteners 0.20; GCC 15.3.0 compiles the original extensions against librsync 2.3.4. `build_historical.py` checks archive hashes and creates isolated launchers that select the original source and put the explicit official GnuPG binary in PATH. No upstream source patches were applied. This deliberately bypasses packaging-only setup commands, not producer algorithms. Per-version `producer-environment.json` records the source, compiler, linked-library, executable, extension, and recipe identities. Record the Nixpkgs revision/derivation and all applied build patches. A compatibility patch cannot silently alter producer file formats. Verify `duplicity --version`, option availability, and a small local full/restore cycle before running the full recipe.

The executed historical profiles use the same byte-path/metadata/type-transition source oracle and all three dates, with `--plain-only --small`. Historical symmetric/public-key/signed profiles, large multipart variants, RSA/other permitted crypto algorithms, non-UTC legacy zones, and additional metadata forms remain pending. If a release requires recipe changes, preserve version-specific argv in provenance and explain the difference rather than overwriting existing corpus truth. Add targeted `--short-filenames`, legacy timestamp/separator options where actually supported, and large encrypted multipart cases. Inspect actual chunk sizes, manifest block semantics, tar headers/termination, signature magic, and OpenPGP packet algorithms for each release; observed 3.0.7 constants cannot be assumed.

Keep large historical fixtures economical: retain complete small chains for each encryption mode, plus one necessary multipart chain per materially different format behavior. Each version's directory needs original object hashes, deterministic source expectations, official restore comparisons, producer/tool identities, and native-reader test results. Unsupported historical crypto algorithms remain explicit rejection tests. Mark a matrix cell complete only after the pinned producer run, independent native comparison, and applicable assurance gate all pass.


Reproduce the historical standard runs using a writable temporary work directory and the required Nixpkgs source selection:

```sh
nix-shell tests/producer/historical-environment.nix --run \
  'python3 tests/producer/build_historical.py --work /tmp/historical-producers --gpg /path/to/official/gpg'
python3 tests/producer/generate.py \
  --duplicity /tmp/historical-producers/producer-0.8.23 \
  --gpg /path/to/official/gpg --expected-version 0.8.23 \
  --plain-only --small --output /tmp/historical-0.8.23-standard
```

Repeat the second command with 2.1.3 and 3.2.1. For 0.8.23 short names add `--producer-option=--short-filenames`; for legacy names add `--producer-option=--old-filenames --producer-option=--time-separator=_`. Use a new output directory for each profile. The generator itself requires Python 3.11+ separately from the launcher's pinned interpreter. Duplicity 3.2.1 restore startup can probe GnuPG loopback/agent support even for plain archives; the isolated agent socket must be available.

Encountered setup/inspection failures are preserved in `tests/fixtures/historical-producers.json`: current Python 3.11/Sphinx and Python 3.13/future dependency constraints, absent GPG in launcher PATH, sandboxed 3.2.1 agent startup, and the obsolete no-footer observation assumption. None required modifying upstream producer algorithms. Actual 3.2.1 gzip volumes include zero padding, including a one-block 512-byte footer; earlier plain profiles end at complete-entry EOF. The generator now records either actual integral all-zero padding or EOF, rejecting nonzero trailing data.

The frozen 3.0.7 corpus retains its original recipe digest and provenance. Its exact generating recipe is available at repository commit `908e330`; current generator changes do not rewrite that historical evidence. Native-reader compatibility is recorded independently from every official producer/restore success.

The [interrupted-producer recipe](../fixtures/duplicity-3.0.7-restart/producer/generate_restart.py) accepts explicit official duplicity/GPG tools and a fresh work directory. The adjacent package README documents reproduction commands, original producer identities, restore receipts, and the restart signature-inventory limitation. Preserve the frozen package's original bytes; record reader acceptance separately.
