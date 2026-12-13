//! Worker dispatch bookkeeping; channel delivery and thread lifecycle stay trusted.
use vstd::prelude::*;

verus! {

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrontendDispatch {
    pub active: Option<u64>,
    pub last: u64,
}

pub open spec fn frontend_dispatch_model(
    dispatch: FrontendDispatch,
    id: u64,
) -> Option<FrontendDispatch> {
    if dispatch.active.is_none() && id > dispatch.last {
        Some(FrontendDispatch { active: Some(id), last: id })
    } else {
        None
    }
}

pub open spec fn frontend_reply_model(
    dispatch: FrontendDispatch,
    reply_id: u64,
) -> FrontendDispatch {
    FrontendDispatch {
        active: if dispatch.active == Some(reply_id) { None } else { dispatch.active },
        last: dispatch.last,
    }
}

impl FrontendDispatch {
    // A candidate is committed by the caller only after successful channel send.
    // Equality to the total model proves rejection while active, strict growth
    // on every admitted begin, and rejection at u64::MAX without wraparound.
    //= docs/parsing-requirements.md#restore-ui-006
    //= type=implementation
    //# The frontend MUST retain one frozen operation's exact snapshot, roots, destination and bounded plan summary across preview and confirmation, and keep at most one active scan, preview or restoration with bounded request/reply queues.
    //= docs/parsing-requirements.md#restore-ui-007
    //= type=implementation
    //# The frontend MUST run plan preparation and filesystem restoration outside the terminal event/render loop, with an operation-specific cancellation token and explicit running/cancellation-requested states.
    pub fn try_begin(self, id: u64) -> (result: Option<FrontendDispatch>)
        ensures
            result == frontend_dispatch_model(self, id),
            result.is_none() <==> (self.active.is_some() || id <= self.last),
            result.is_some() ==> (
                self.active.is_none()
                && result.unwrap().active == Some(id)
                && result.unwrap().last == id
                && result.unwrap().last > self.last
            ),
    {
        if self.active.is_some() || id <= self.last {
            None
        } else {
            Some(FrontendDispatch { active: Some(id), last: id })
        }
    }

    // Reply observations cannot lower the ID high-water mark. A different ID
    // (including startup's reserved zero) cannot retire the current operation.
    //= docs/parsing-requirements.md#restore-ui-006
    //= type=implementation
    //# The frontend MUST retain one frozen operation's exact snapshot, roots, destination and bounded plan summary across preview and confirmation, and keep at most one active scan, preview or restoration with bounded request/reply queues.
    //= docs/parsing-requirements.md#restore-ui-007
    //= type=implementation
    //# The frontend MUST run plan preparation and filesystem restoration outside the terminal event/render loop, with an operation-specific cancellation token and explicit running/cancellation-requested states.
    pub fn note_reply(self, reply_id: u64) -> (result: FrontendDispatch)
        ensures
            result == frontend_reply_model(self, reply_id),
            result.active == if self.active == Some(reply_id) { None } else { self.active },
            result.last == self.last,
    {
        FrontendDispatch {
            active: if self.active == Some(reply_id) { None } else { self.active },
            last: self.last,
        }
    }
}

}

#[cfg(test)]
mod tests {
    use super::FrontendDispatch;

    //= docs/parsing-requirements.md#restore-ui-006
    //= type=test
    //# The frontend MUST retain one frozen operation's exact snapshot, roots, destination and bounded plan summary across preview and confirmation, and keep at most one active scan, preview or restoration with bounded request/reply queues.
    //= docs/parsing-requirements.md#restore-ui-007
    //= type=test
    //# The frontend MUST run plan preparation and filesystem restoration outside the terminal event/render loop, with an operation-specific cancellation token and explicit running/cancellation-requested states.
    #[test]
    fn begin_when_idle_sets_active_and_last() {
        let idle = FrontendDispatch {
            active: None,
            last: 4,
        };
        assert_eq!(
            idle.try_begin(5),
            Some(FrontendDispatch {
                active: Some(5),
                last: 5
            })
        );
        assert_eq!(
            idle.try_begin(u64::MAX),
            Some(FrontendDispatch {
                active: Some(u64::MAX),
                last: u64::MAX
            })
        );
    }

    //= docs/parsing-requirements.md#restore-ui-006
    //= type=test
    //# The frontend MUST retain one frozen operation's exact snapshot, roots, destination and bounded plan summary across preview and confirmation, and keep at most one active scan, preview or restoration with bounded request/reply queues.
    #[test]
    fn begin_when_active_fails() {
        for active in [0, 4] {
            let busy = FrontendDispatch {
                active: Some(active),
                last: active,
            };
            assert_eq!(busy.try_begin(active + 1), None);
        }
    }

    //= docs/parsing-requirements.md#restore-ui-006
    //= type=test
    //# The frontend MUST retain one frozen operation's exact snapshot, roots, destination and bounded plan summary across preview and confirmation, and keep at most one active scan, preview or restoration with bounded request/reply queues.
    #[test]
    fn begin_with_stale_id_fails() {
        let idle = FrontendDispatch {
            active: None,
            last: 4,
        };
        for id in [0, 3, 4] {
            assert_eq!(idle.try_begin(id), None);
        }
        let exhausted = FrontendDispatch {
            active: None,
            last: u64::MAX,
        };
        assert_eq!(exhausted.try_begin(0), None);
        assert_eq!(exhausted.try_begin(u64::MAX), None);
    }

    //= docs/parsing-requirements.md#restore-ui-007
    //= type=test
    //# The frontend MUST run plan preparation and filesystem restoration outside the terminal event/render loop, with an operation-specific cancellation token and explicit running/cancellation-requested states.
    #[test]
    fn matching_reply_clears_active_and_preserves_last() {
        for id in [0, 4, u64::MAX] {
            let busy = FrontendDispatch {
                active: Some(id),
                last: id,
            };
            assert_eq!(
                busy.note_reply(id),
                FrontendDispatch {
                    active: None,
                    last: id
                }
            );
        }
    }

    //= docs/parsing-requirements.md#restore-ui-006
    //= type=test
    //# The frontend MUST retain one frozen operation's exact snapshot, roots, destination and bounded plan summary across preview and confirmation, and keep at most one active scan, preview or restoration with bounded request/reply queues.
    #[test]
    fn stale_reply_leaves_active_and_last_unchanged() {
        let busy = FrontendDispatch {
            active: Some(4),
            last: 4,
        };
        for id in [0, 3, 5, u64::MAX] {
            assert_eq!(busy.note_reply(id), busy);
        }
        let idle = FrontendDispatch {
            active: None,
            last: 4,
        };
        assert_eq!(idle.note_reply(4), idle);
    }

    //= docs/parsing-requirements.md#restore-ui-006
    //= type=test
    //# The frontend MUST retain one frozen operation's exact snapshot, roots, destination and bounded plan summary across preview and confirmation, and keep at most one active scan, preview or restoration with bounded request/reply queues.
    //= docs/parsing-requirements.md#restore-ui-007
    //= type=test
    //# The frontend MUST run plan preparation and filesystem restoration outside the terminal event/render loop, with an operation-specific cancellation token and explicit running/cancellation-requested states.
    #[test]
    fn sequential_begin_reply_round_trip() {
        let startup = FrontendDispatch {
            active: Some(0),
            last: 0,
        };
        assert_eq!(startup.try_begin(1), None);
        let first = startup.note_reply(0).try_begin(1).unwrap();
        let idle = first.note_reply(1);
        assert_eq!(idle.try_begin(1), None);
        let second = idle.try_begin(2).unwrap();
        assert!(second.last > first.last);
        assert_eq!(second.note_reply(1), second);
        assert_eq!(second.try_begin(3), None);
        assert_eq!(
            second.note_reply(2),
            FrontendDispatch {
                active: None,
                last: 2
            }
        );
    }
}
