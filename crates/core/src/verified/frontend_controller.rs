//! Ownership transitions at the browser and worker boundaries.
#[cfg(verus_keep_ghost)]
use super::frontend_ack::ready_model;
use super::frontend_ack::Acknowledgment;
use vstd::prelude::*;

verus! {

//= docs/parsing-requirements.md#restore-ui-004
//= type=implementation
//# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
pub fn confirm_preview<T>(
    preview: Option<T>,
    ack: Acknowledgment,
    enter: bool,
) -> (result: (Option<T>, Acknowledgment, Option<T>))
    ensures
        enter && preview is Some && ready_model(ack) ==> {
            &&& result.0 is None
            &&& !result.1.armed
            &&& result.1.len == 0
            &&& result.2 == preview
        },
        !(enter && preview is Some && ready_model(ack)) ==> result == (preview, ack, None),
{
    if enter && preview.is_some() {
        let (next_ack, confirmed) = ack.take_confirmation();
        if confirmed {
            return (None, next_ack, preview);
        }
    }
    (preview, ack, None)
}

/// Invoke when inputs change or the browser abandons a preview.
//= docs/parsing-requirements.md#restore-ui-004
//= type=implementation
//# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
pub fn invalidate_preview<T>(
    _preview: Option<T>,
    ack: Acknowledgment,
) -> (result: (Option<T>, Acknowledgment))
    ensures result.0 is None, !result.1.armed, result.1.len == 0,
{
    (None, ack.clear())
}

//= docs/parsing-requirements.md#restore-ui-012
//= type=implementation
//# On a controlled terminal I/O failure or shutdown during active restoration, the frontend MUST request cancellation, close or signal its worker request path, attempt terminal-state restoration, drain and join the worker without bounded-channel deadlock, retain its typed result, and attempt escaped final-result reporting through an available non-raw output sink before controlled exit.
pub fn retain_restore_result<T>(
    retained: Option<T>,
    observed: Option<T>,
) -> (result: Option<T>)
    ensures
        observed is Some ==> result == observed,
        observed is None ==> result == retained,
{
    match observed {
        Some(value) => Some(value),
        None => retained,
    }
}

}
