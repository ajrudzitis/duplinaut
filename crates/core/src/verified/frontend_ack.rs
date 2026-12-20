//! Bounded acknowledgment transitions. The browser decides when a concrete
//! preview may arm and which key events reach these transitions.
use vstd::prelude::*;

verus! {

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Acknowledgment {
    pub armed: bool,
    pub text: [u8; 7],
    pub len: usize,
}

pub open spec fn new_model() -> Acknowledgment {
    Acknowledgment { armed: false, text: [0, 0, 0, 0, 0, 0, 0], len: 0 }
}

pub open spec fn clear_model(_ack: Acknowledgment) -> Acknowledgment {
    new_model()
}

pub open spec fn arm_model(ack: Acknowledgment) -> Acknowledgment {
    Acknowledgment { armed: true, ..ack }
}

pub open spec fn input_model(ack: Acknowledgment, byte: u8) -> Acknowledgment {
    if ack.armed && byte <= 127 && ack.len < 7 {
        Acknowledgment {
            armed: ack.armed,
            text: vstd::array::spec_array_update(ack.text, ack.len as int, byte),
            len: (ack.len + 1) as usize,
        }
    } else {
        ack
    }
}

pub open spec fn backspace_model(ack: Acknowledgment) -> Acknowledgment {
    if ack.armed && ack.len > 0 {
        Acknowledgment { len: (ack.len - 1) as usize, ..ack }
    } else {
        ack
    }
}

pub open spec fn ready_model(ack: Acknowledgment) -> bool {
    ack.armed && ack.len == 7
        && ack.text@ == seq![b'r', b'e', b's', b't', b'o', b'r', b'e']
}

pub open spec fn take_confirmation_model(ack: Acknowledgment) -> (Acknowledgment, bool) {
    if ready_model(ack) { (clear_model(ack), true) } else { (ack, false) }
}

impl Acknowledgment {
    //= docs/parsing-requirements.md#restore-ui-004
    //= type=implementation
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    pub fn new() -> (result: Self)
        ensures result == new_model(), !result.armed, result.len == 0,
    {
        Self { armed: false, text: [0, 0, 0, 0, 0, 0, 0], len: 0 }
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=implementation
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    pub fn clear(self) -> (result: Self)
        ensures result == clear_model(self), !result.armed, result.len == 0,
    {
        Self::new()
    }

    // Only the browser's rendered-preview/input-drain boundary calls arm.
    //= docs/parsing-requirements.md#restore-ui-004
    //= type=implementation
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    pub fn arm(self) -> (result: Self)
        ensures result == arm_model(self),
            result.armed, result.text == self.text, result.len == self.len,
    {
        Self { armed: true, ..self }
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=implementation
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    pub fn input(self, byte: u8) -> (result: Self)
        requires self.len <= 7,
        ensures result == input_model(self, byte), result.len <= 7,
            result.armed == self.armed,
            self.len == 7 ==> result == self,
    {
        if self.armed && byte <= 127 && self.len < 7 {
            let mut text = self.text;
            text[self.len] = byte;
            Self { armed: self.armed, text, len: self.len + 1 }
        } else {
            self
        }
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=implementation
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    pub fn backspace(self) -> (result: Self)
        requires self.len <= 7,
        ensures result == backspace_model(self), result.len <= 7,
            result.armed == self.armed,
    {
        if self.armed && self.len > 0 {
            Self { len: self.len - 1, ..self }
        } else {
            self
        }
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=implementation
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    pub fn ready(self) -> (result: bool)
        ensures result == ready_model(self),
            result <==> (self.armed && self.len == 7
                && self.text@ == seq![b'r', b'e', b's', b't', b'o', b'r', b'e']),
    {
        let result = self.armed && self.len == 7
            && self.text[0] == b'r' && self.text[1] == b'e'
            && self.text[2] == b's' && self.text[3] == b't'
            && self.text[4] == b'o' && self.text[5] == b'r'
            && self.text[6] == b'e';
        proof {
            if result {
                assert(self.text@ =~= seq![b'r', b'e', b's', b't', b'o', b'r', b'e']);
            }
        }
        result
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=implementation
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    pub fn take_confirmation(self) -> (result: (Self, bool))
        ensures result == take_confirmation_model(self),
            result.1 == ready_model(self),
            result.1 ==> (!result.0.armed && result.0.len == 0
                && result.0.text == new_model().text
                && !take_confirmation_model(result.0).1),
            !result.1 ==> result.0 == self,
    {
        if self.ready() { (self.clear(), true) } else { (self, false) }
    }
}

// Confirmation clears the arm; subsequent edits cannot rearm or refire it.
// Combined with input/backspace preserving armed, this covers any number of
// edits and Enter events until the browser explicitly arms a fresh preview.
pub proof fn confirmation_cannot_refire(ack: Acknowledgment, byte: u8)
    ensures
        take_confirmation_model(ack).1 ==> (
            !take_confirmation_model(take_confirmation_model(ack).0).1
            && !take_confirmation_model(input_model(take_confirmation_model(ack).0, byte)).1
            && !take_confirmation_model(backspace_model(take_confirmation_model(ack).0)).1
        ),
{
}

}

#[cfg(test)]
mod tests {
    use super::Acknowledgment;

    fn typed(word: &[u8]) -> Acknowledgment {
        word.iter()
            .fold(Acknowledgment::new().arm(), |ack, byte| ack.input(*byte))
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=test
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    #[test]
    fn ready_requires_exact_ascii_word() {
        assert!(typed(b"restore").ready());
        for word in [
            b"".as_slice(),
            b"restor",
            b"Restore",
            b"restorE",
            b"rrrrrrr",
            b"restore ",
        ] {
            // Overflow is ignored, so the accepted prefix remains ready.
            assert_eq!(typed(word).ready(), word.starts_with(b"restore"));
        }
        for index in 0..7 {
            for byte in 0..=127 {
                let mut word = *b"restore";
                word[index] = byte;
                assert_eq!(typed(&word).ready(), word == *b"restore");
            }
        }
        let ack = typed(b"restore");
        assert!(!Acknowledgment {
            armed: false,
            ..ack
        }
        .ready());
        assert_eq!(typed(&[255]).len, 0);
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=test
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    #[test]
    fn overflow_is_ignored() {
        for word in [b"restore".as_slice(), b"invalid"] {
            let ack = typed(word);
            for byte in 0..=255 {
                assert_eq!(ack.input(byte), ack);
            }
            assert_eq!(ack.len, 7);
        }
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=test
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    #[test]
    fn backspace_edits_only_armed_nonempty_text() {
        let mut ack = typed(b"restore").backspace();
        assert_eq!(ack.len, 6);
        assert!(!ack.ready());
        assert!(ack.input(b'e').ready());
        for _ in 0..8 {
            ack = ack.backspace();
        }
        assert_eq!(ack.len, 0);
        let unarmed = Acknowledgment {
            armed: false,
            ..typed(b"restore")
        };
        assert_eq!(unarmed.backspace(), unarmed);
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=test
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    #[test]
    fn clear_disarms_and_empties() {
        assert_eq!(typed(b"restore").clear(), Acknowledgment::new());
        assert_eq!(typed(b"wrong").clear(), Acknowledgment::new());
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=test
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    #[test]
    fn confirmation_fires_once_until_rearmed() {
        let (mut ack, fired) = typed(b"restore").take_confirmation();
        assert!(fired);
        assert_eq!(ack, Acknowledgment::new());
        for byte in b"restore" {
            ack = ack.input(*byte).backspace();
            let (next, fired) = ack.take_confirmation();
            assert!(!fired);
            ack = next;
        }
        assert!(!ack.take_confirmation().1);
        ack = ack.arm();
        for byte in b"restore" {
            ack = ack.input(*byte);
        }
        assert!(ack.take_confirmation().1);
    }

    //= docs/parsing-requirements.md#restore-ui-004
    //= type=test
    //# The frontend MUST start at most one restoration operation only when its displayed successful `r` preview receives the exact ASCII acknowledgment `restore` followed by Enter, and MUST clear that acknowledgment and disarm confirmation when its snapshot, roots or destination changes or the user leaves that preview.
    #[test]
    fn confirmation_without_armed_exact_word_does_not_fire() {
        for ack in [
            Acknowledgment::new(),
            Acknowledgment::new().arm(),
            typed(b"restor"),
            typed(b"invalid"),
            Acknowledgment {
                armed: false,
                ..typed(b"restore")
            },
        ] {
            assert_eq!(ack.take_confirmation(), (ack, false));
        }
        assert_eq!(Acknowledgment::new().input(b'r'), Acknowledgment::new());
    }
}
