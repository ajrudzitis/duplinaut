//! Creation-journal phases inside the exclusively owned Linux staging namespace.
use vstd::prelude::*;

verus! {

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalPhase {
    Unattempted,
    PossiblyCreated,
    Created,
}

// Arming is unconditional, even if a slot was previously attempted. Until a
// successful syscall is recorded, cleanup must treat the entry as possible.
pub open spec fn journal_phase_after_attempt_model(
    prior: JournalPhase,
    syscall_succeeded: bool,
) -> JournalPhase {
    match (prior, syscall_succeeded) {
        (_, true) => JournalPhase::Created,
        (_, false) => JournalPhase::PossiblyCreated,
    }
}

//= docs/parsing-requirements.md#restore-013
//= type=implementation
//# The backend MUST pre-reserve a journal state for every attempted creation and preserve possibly-created as well as definitely-created entries through handled failure cleanup.
pub fn journal_phase_after_attempt(
    prior: JournalPhase,
    syscall_succeeded: bool,
) -> (next: JournalPhase)
    ensures
        next == journal_phase_after_attempt_model(prior, syscall_succeeded),
        next != JournalPhase::Unattempted,
{
    match (prior, syscall_succeeded) {
        (_, true) => JournalPhase::Created,
        (_, false) => JournalPhase::PossiblyCreated,
    }
}

pub open spec fn journal_entry_attempted_model(phase: JournalPhase) -> bool {
    phase != JournalPhase::Unattempted
}

//= docs/parsing-requirements.md#restore-013
//= type=implementation
//# The backend MUST pre-reserve a journal state for every attempted creation and preserve possibly-created as well as definitely-created entries through handled failure cleanup.
pub fn journal_entry_attempted(phase: JournalPhase) -> (attempted: bool)
    ensures attempted == journal_entry_attempted_model(phase),
{
    !matches!(phase, JournalPhase::Unattempted)
}

}

#[cfg(test)]
mod tests {
    use super::{journal_entry_attempted, journal_phase_after_attempt, JournalPhase as Phase};

    #[test]
    //= docs/parsing-requirements.md#restore-012
    //= type=test
    //# The backend MUST enforce independent checked budgets for created entries, retained directory FDs, owned metadata, path/name/target bytes, total regular payload bytes, forward work, staging-name attempts, and cleanup work before the associated allocation or syscall.
    //= docs/parsing-requirements.md#restore-013
    //= type=test
    //# The backend MUST pre-reserve a journal state for every attempted creation and preserve possibly-created as well as definitely-created entries through handled failure cleanup.
    fn journal_arm_marks_attempted() {
        assert!(!journal_entry_attempted(Phase::Unattempted));
        for prior in [Phase::Unattempted, Phase::PossiblyCreated, Phase::Created] {
            let armed = journal_phase_after_attempt(prior, false);
            assert_eq!(armed, Phase::PossiblyCreated);
            assert!(journal_entry_attempted(armed));
        }
    }

    #[test]
    //= docs/parsing-requirements.md#restore-013
    //= type=test
    //# The backend MUST pre-reserve a journal state for every attempted creation and preserve possibly-created as well as definitely-created entries through handled failure cleanup.
    fn journal_success_commits_created() {
        for prior in [Phase::Unattempted, Phase::PossiblyCreated, Phase::Created] {
            let created = journal_phase_after_attempt(prior, true);
            assert_eq!(created, Phase::Created);
            assert!(journal_entry_attempted(created));
        }
    }

    #[test]
    //= docs/parsing-requirements.md#restore-013
    //= type=test
    //# The backend MUST pre-reserve a journal state for every attempted creation and preserve possibly-created as well as definitely-created entries through handled failure cleanup.
    fn journal_failure_remains_possibly_created() {
        let armed = journal_phase_after_attempt(Phase::Unattempted, false);
        let failed = journal_phase_after_attempt(armed, false);
        assert_eq!(failed, Phase::PossiblyCreated);
        assert!(journal_entry_attempted(failed));
    }
}
