//! Definite-only retry admission for the native frontend's observed backend
//! outcome, including an unavailable result.
use vstd::prelude::*;

verus! {

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnpublishedKind {
    pub uncertain_outer: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestoreOutcomeKind {
    Published,
    Unpublished(UnpublishedKind),
    PublicationIndeterminate,
}

pub open spec fn retry_allowed_model(kind: RestoreOutcomeKind) -> bool {
    match kind {
        RestoreOutcomeKind::Unpublished(u) => !u.uncertain_outer,
        _ => false,
    }
}

// UI-010 attendance is limited to preserving the backend outcome distinction
// for policy; this helper proves no rendering or identity-escaping property.
//= docs/parsing-requirements.md#restore-ui-009
//= type=implementation
//# The frontend MUST refrain from automatic retry, rollback, destination inspection-based outcome promotion or modifying cleanup after publication uncertainty or an unavailable worker outcome.
//= docs/parsing-requirements.md#restore-ui-010
//= type=implementation
//# The frontend MUST render destination, selected paths, staging/candidate names and diagnostics using reversible terminal-safe byte escaping, preserving complete backend identity and warning fields in the accessible final result.
pub fn retry_allowed(kind: RestoreOutcomeKind) -> (result: bool)
    ensures result == retry_allowed_model(kind),
{
    match kind {
        RestoreOutcomeKind::Unpublished(u) => !u.uncertain_outer,
        _ => false,
    }
}

//= docs/parsing-requirements.md#restore-ui-009
//= type=implementation
//# The frontend MUST refrain from automatic retry, rollback, destination inspection-based outcome promotion or modifying cleanup after publication uncertainty or an unavailable worker outcome.
pub fn retry_after_result(outcome: Option<RestoreOutcomeKind>) -> (result: bool)
    ensures
        result == match outcome {
            Some(kind) => retry_allowed_model(kind),
            None => false,
        },
{
    match outcome {
        Some(kind) => retry_allowed(kind),
        None => false,
    }
}

}

#[cfg(test)]
mod tests {
    use super::{retry_allowed, RestoreOutcomeKind, UnpublishedKind};

    //= docs/parsing-requirements.md#restore-ui-009
    //= type=test
    //# The frontend MUST refrain from automatic retry, rollback, destination inspection-based outcome promotion or modifying cleanup after publication uncertainty or an unavailable worker outcome.
    //= docs/parsing-requirements.md#restore-ui-010
    //= type=test
    //# The frontend MUST render destination, selected paths, staging/candidate names and diagnostics using reversible terminal-safe byte escaping, preserving complete backend identity and warning fields in the accessible final result.
    #[test]
    fn retry_allowed_only_for_definite_unpublished() {
        assert!(retry_allowed(RestoreOutcomeKind::Unpublished(
            UnpublishedKind {
                uncertain_outer: false,
            }
        )));
    }

    //= docs/parsing-requirements.md#restore-ui-009
    //= type=test
    //# The frontend MUST refrain from automatic retry, rollback, destination inspection-based outcome promotion or modifying cleanup after publication uncertainty or an unavailable worker outcome.
    //= docs/parsing-requirements.md#restore-ui-010
    //= type=test
    //# The frontend MUST render destination, selected paths, staging/candidate names and diagnostics using reversible terminal-safe byte escaping, preserving complete backend identity and warning fields in the accessible final result.
    #[test]
    fn published_indeterminate_and_uncertain_forbid_retry() {
        for kind in [
            RestoreOutcomeKind::Published,
            RestoreOutcomeKind::PublicationIndeterminate,
            RestoreOutcomeKind::Unpublished(UnpublishedKind {
                uncertain_outer: true,
            }),
        ] {
            assert!(!retry_allowed(kind));
        }
    }
}
