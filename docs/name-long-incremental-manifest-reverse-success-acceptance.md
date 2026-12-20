# PARSE-NAME-001 Long IncrementalManifest Reverse-Success Acceptance

**Status:** Specification and implementation passed independent review; full local workspace CI passed. Hosted Linux assurance and Duvet Pages pass in [run 46120286935](https://github.com/ajrudzitis/duplinaut/actions/runs/46120286935).

## Goal and scope

Prove the positive reverse-success implication for the existing long `IncrementalManifest` raw-body model:

> For any body, configured timestamp separator, and modeled fields, if `long_incremental_manifest_raw_body_model(input, separator, start, end, envelope, partial)` holds, then production `body(input, ObjectKind::IncrementalManifest, false, separator)` returns exactly an `ObjectName` with `kind = IncrementalManifest`, `short = false`, those start/end timestamps, `volume = None`, the modeled envelope, and partial flag.

This is positive success refinement only, mapped to `PARSE-NAME-001` classification semantics.

## Existing model and witness-alignment risk

Reuse the existing definitions in `crates/core/src/names.rs`:

- `long_incremental_manifest_raw_body_model` is the antecedent. It existentially chooses start, interval-marker, end, trailer, and suffix splits, plus the semantic field tuple.
- `long_incremental_manifest_fields_model` models the configured timestamp interval, exact `to` marker, strictly increasing endpoint policy, and manifest trailer/suffix profile.
- `body_success_result_model` states the forward direction: an `Ok(name)` is consistent with the raw-body model.
- `long_incremental_manifest_body_fields` already refines a valid field model to an exact successful `ObjectName`; it does not prove the raw-model converse through the production `body` route.
- Production dispatch is `body(input, ObjectKind::IncrementalManifest, false, separator)`; this route calls deterministic dot-field extraction and then the field parser.
- Keep `names::tests::long_incremental_manifest_body_raw_result_matrix` and `long_incremental_manifest_body_exact_error_edge_matrix` as regression evidence.

The raw-body model existentially chooses four dot-field boundaries, while production dispatch extracts them deterministically. The proof must derive alignment for timestamp, literal `to` marker, end timestamp, trailer and suffix witnesses so exact interval and profile fields reach the same parser path. Acceptance is conditional on strict Verus proof; examples or an assumed witness alignment do not suffice.

## Requirements

1. MUST prove the implication from `long_incremental_manifest_raw_body_model` to the exact successful production `body` result. The result must match `ObjectKind::IncrementalManifest`, `short == false`, `start`, `end`, `volume == None`, `envelope`, and `partial`.
2. MUST prove alignment between the model's existential timestamp/marker/trailer/suffix witnesses and deterministic production extraction; derive the alignment rather than presume the model witnesses equal production slices.
3. MUST separately establish a concrete non-vacuous antecedent witness in strict Verus: `long_incremental_manifest_raw_body_model(b"19700101T000000Z.to.19700101T000001Z.manifest", b':', 0, 1, Envelope::Plain, false)` (using the appropriate Verus sequence form). This is the existing canonical UTC, epoch-0-to-epoch-1, `to`, plain-manifest matrix case.
4. MUST run focused Verus proof under the repository's strict no-cheating configuration. Both implication and witness must be discharged without `assume`, `external_body`, proof bypasses, or weakened obligations.
5. MUST preserve existing production behavior unless a proof-driven implementation adjustment is needed. Such an adjustment must preserve existing successful results and error behavior; malformed-input/error completeness is outside this acceptance.
6. MUST retain the existing 24-case native body-parser regression matrix: three UTC-equivalent increasing interval spellings (canonical UTC, legacy UTC, and legacy explicit-zone) crossed with eight supported suffix profiles, asserting exact `ObjectName` results. Any new theorem-facing positive test MUST link specifically to positive `PARSE-NAME-001` semantics.
7. MUST add the reverse-success proof and positive-result evidence under `PARSE-NAME-001` in Duvet. Preserve existing `PARSE-NAME-004` canonical timestamp, `PARSE-NAME-006` increasing-interval, and `PARSE-NAME-007` configured-separator evidence separately; do not claim this converse independently proves those requirements.
8. MUST leave the existing `PARSE-NAME-010` field-error refinement and its exact error-domain test unchanged; this slice adds no error claim.

## Verification and acceptance evidence

- Focused strict Verus proof of the reverse-success implication and concrete antecedent witness.
- Existing `names::tests::long_incremental_manifest_body_raw_result_matrix` and relevant error/edge tests pass without weakened assertions.
- Focused Duvet queries and complete trace show the new proof and positive-result evidence under `PARSE-NAME-001`; existing `PARSE-NAME-004`, `PARSE-NAME-006`, `PARSE-NAME-007`, and `PARSE-NAME-010` evidence remains distinct.
- Formatting, strict Clippy, full core tests, full `cargo xtask ci`, hosted Linux assurance, and Duvet report publication pass.
- Independent proof review examines witness alignment, non-vacuity, exact result fields, and absence of assumptions or weakened conditions. Independent implementation/test review confirms the test exercises the production dispatch route.

## Exclusions

This acceptance does not prove malformed-input/error completeness, scanner/raw split-model correctness, the full filename grammar, reverse success for another body route, parse-name controller refinement, or a raw-model iff theorem. It does not expand the standalone timestamp, interval-order, separator, or error-domain requirements.

## Checklist

- [x] Independent specification review accepts the theorem scope and witness-alignment obligation.
- [x] Implementation, concrete antecedent witness, and strict Verus implication pass independent review.
- [x] Existing exact-result regression tests, Duvet trace, formatting, strict Clippy, and full core tests pass.
- [x] Local full assurance passes; hosted Linux assurance plus Duvet publication passed in [run 46120286935](https://github.com/ajrudzitis/duplinaut/actions/runs/46120286935).
- [x] Scoped acceptance is recorded without closing broader filename-parser/controller work.
