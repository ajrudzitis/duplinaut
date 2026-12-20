# Complete `parse_name` raw-grammar iff (issue #6, F-1)

Status: strict local raw-grammar proof complete; the `names` gate is enabled.
Hosted Linux acceptance remains pending.

## Actual gap

The scanner was already exact: `name_candidate_remainders` equates recognition
with `name_candidate_table_has_stem_model` and every borrowed remainder with
`name_candidate_remainder_model`. Prefix, stem, candidate merge/finalization,
and the twelve-route partition were already proved. Each route already proved
success soundness and the reverse implication from its raw-body model to the
exact returned `ObjectName`. No scanner or field grammar needed to be rederived.

The missing obligations were at composition boundaries (line references below
are to the starting commit `29f8cbf`, `crates/core/src/names.rs`):

- `parse_name_preflight_result_model` (11790, public contract at 11944) returned
  `true` after valid preflight, so the public contract placed no constraint on
  the subsequent result.
- `body_outcome_result_model` (5657) constrained successful results and the
  error domain, but permitted `Malformed` even if a raw-body model admitted a
  name. Thus the existential outcomes in `parse_name_after_preflight` (11988) did not fix
  the successful candidates or the final result uniquely.
- `name_preflight_contract_model` (11765) chained unparenthesized quantifiers. An empty
  prefix could make later prefix/basename conjuncts vacuous. The predicate now
  composes the existing configuration and basename models directly.

## Earned theorem

`parse_name` unconditionally ensures:

```text
result == parse_name_grammar_model(input@, config)
```

This model is total. It first selects configuration failure, then the size
limit, then invalid basename bytes, in the established order. Otherwise it
constructs exactly twelve candidates from the existing prefix/stem models and
the existing raw-body success predicate, and applies the existing candidate
controller (including recognition, ignored malformed competing candidates,
identical-success merging, ambiguity, and final malformed/unrelated selection).

`name_body_grammar_model` returns `Some` of a raw-model-admitted `ObjectName`
exactly when one exists, and `None` otherwise. Its guarded choice does not
mention an execution result. Dispatch now carries every route's reverse-success
contract through `body_outcome_result_model`: every admitted name must equal
`Ok(name)`. Together with success soundness this proves uniqueness and excludes
an error whenever a valid body exists. Consequently a rejected body admits no
name; under valid configuration the existing error-domain proof makes that
error exactly `Malformed`.

`lemma_name_body_grammar_candidate` turns this bidirectional outcome relation
into exact equality with the functional body model. The post-preflight proof
uses the existing scanner and body-collection contracts to establish equality
of all twelve candidates, then reuses the controller contract. Both public and
post-preflight functions ensure the total result equality. The earlier
preflight and existential-outcomes contracts are retained and strengthened.

No parser algorithm, stem/field/suffix grammar, route implementation, error
precedence, trust declaration, or gate enforcement is weakened.

## Regression and trace evidence

`public_parse_name_raw_grammar_rejects_truncations_and_invalid_body_bytes`
checks all twelve configured-prefix examples against exact successful results,
every proper truncation, each body byte replaced by `0xff`, and excess fields.
The injected byte passes basename preflight, exercising body rejection.
Existing matrices cover all suffixes/envelopes/partial flags, numeric and
calendar boundaries, interval ordering, prefix near misses, preflight
precedence, and success despite an overlapping malformed stem.

The `names` milestone registers the public/post-preflight contracts, body iff,
and candidate lemma, alongside the existing component proofs. Duvet checks
implementation and test annotations for every PARSE-NAME-001 through 007.

## Local validation

The strict focused names check reports `170 verified, 0 errors`. Full
`cargo xtask verify` reports `2047`, `3183`, and `1375` verified declarations,
each with zero errors. Core tests pass all 468 tests including doctests (41
names integration tests); Duvet trace, formatting, and strict workspace Clippy
pass. Full CI repeats these checks and validates registered named tests.

Acceptance uses the following commands through the repository Nix shell, with
`/Users/aleks/code/duplicity-tui-rs/tools/env.sh` sourced:

```sh
cargo xtask doctor
cargo xtask verify
cargo xtask trace
cargo test -p duplicity-core
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo xtask ci
```

The full commands use fresh workspace verification targets and `--no-cheating`;
`ci` additionally validates all registered named tests. Exact final summaries
are recorded in the workstream completion report and generated
`target/assurance/{verify,ci}.json` evidence. Hosted Linux acceptance is not
claimed here.
