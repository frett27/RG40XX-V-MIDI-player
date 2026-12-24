//! Decoding of the MIDI byte stream, for the display.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    NoteOff {
        channel: u8,
        key: u8,
    },
    NoteOn {
        channel: u8,
        key: u8,
        velocity: u8,
    },
    KeyPressure {
        channel: u8,
        key: u8,
        value: u8,
    },
    Control {
        channel: u8,
        controller: u8,
        value: u8,
    },
    Program {
        channel: u8,
        program: u8,
    },
    ChannelPressure {
        channel: u8,
        value: u8,
    },
    /// Centre at 0, -8192 to 8191.
    PitchBend {
        channel: u8,
        value: i16,
    },
    /// Number of bytes between the start and end markers.
    SysEx {
        length: usize,
    },
    /// System common or real-time message, by its status byte.
    System(u8),
}

/// Messages can be cut anywhere between two reads, so the state is kept.
#[derive(Default)]
pub struct Parser {
    /// Last status byte, 0 for none. Channel messages may omit a repeated one.
    status: u8,
    data: [u8; 2],
    count: usize,
    sysex: Option<usize>,
}

impl Parser {
    pub fn push(&mut self, byte: u8) -> Option<Message> {
        match byte {
            // Real-time messages may come in the middle of another message.
            0xf8..=0xff => Some(Message::System(byte)),
            0xf0 => {
                self.status = 0;
                self.sysex = Some(0);
                None
            }
            0xf7 => {
                self.status = 0;
                self.sysex.take().map(|length| Message::SysEx { length })
            }
            0x80..=0xf6 => {
                self.sysex = None;
                self.status = byte;
                self.count = 0;
                self.complete()
            }
            _ => {
                if let Some(length) = &mut self.sysex {
                    *length += 1;
                    return None;
                }
                if self.status == 0 {
                    return None;
                }
                self.data[self.count] = byte;
                self.count += 1;
                self.complete()
            }
        }
    }

    fn complete(&mut self) -> Option<Message> {
        let expected = match self.status {
            0xc0..=0xdf | 0xf1 | 0xf3 => 1,
            0xf4..=0xf6 => 0,
            _ => 2,
        };
        if self.count < expected {
            return None;
        }
        self.count = 0;
        let channel = self.status & 0x0f;
        let [first, second] = self.data;
        Some(match self.status & 0xf0 {
            0x90 if second > 0 => Message::NoteOn {
                channel,
                key: first,
                velocity: second,
            },
            0x80 | 0x90 => Message::NoteOff {
                channel,
                key: first,
            },
            0xa0 => Message::KeyPressure {
                channel,
                key: first,
                value: second,
            },
            0xb0 => Message::Control {
                channel,
                controller: first,
                value: second,
            },
            0xc0 => Message::Program {
                channel,
                program: first,
            },
            0xd0 => Message::ChannelPressure {
                channel,
                value: first,
            },
            0xe0 => Message::PitchBend {
                channel,
                value: (i16::from(second) << 7 | i16::from(first)) - 8192,
            },
            _ => {
                let status = std::mem::take(&mut self.status);
                Message::System(status)
            }
        })
    }
}

/// `C4` for key 60.
pub fn note_name(key: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!(
        "{}{}",
        NAMES[usize::from(key % 12)],
        i16::from(key / 12) - 1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(bytes: &[u8]) -> Vec<Message> {
        let mut parser = Parser::default();
        bytes.iter().filter_map(|byte| parser.push(*byte)).collect()
    }

    #[test]
    fn repeated_status_can_be_omitted() {
        assert_eq!(
            parse(&[0x91, 60, 100, 64, 90, 60, 0]),
            [
                Message::NoteOn {
                    channel: 1,
                    key: 60,
                    velocity: 100
                },
                Message::NoteOn {
                    channel: 1,
                    key: 64,
                    velocity: 90
                },
                Message::NoteOff {
                    channel: 1,
                    key: 60
                },
            ]
        );
    }

    #[test]
    fn clock_inside_a_message_does_not_break_it() {
        assert_eq!(
            parse(&[0xb0, 0xf8, 7, 0xf8, 127]),
            [
                Message::System(0xf8),
                Message::System(0xf8),
                Message::Control {
                    channel: 0,
                    controller: 7,
                    value: 127
                },
            ]
        );
    }

    #[test]
    fn sysex_is_measured_and_ends_the_running_status() {
        assert_eq!(
            parse(&[0x90, 60, 100, 0xf0, 1, 2, 3, 0xf7, 60, 0]),
            [
                Message::NoteOn {
                    channel: 0,
                    key: 60,
                    velocity: 100
                },
                Message::SysEx { length: 3 },
            ]
        );
    }

    #[test]
    fn pitch_bend_is_centred() {
        assert_eq!(
            parse(&[0xe0, 0, 64, 0, 0, 127, 127]),
            [0, -8192, 8191].map(|value| Message::PitchBend { channel: 0, value })
        );
    }

    #[test]
    fn middle_c_is_c4() {
        assert_eq!(note_name(60), "C4");
        assert_eq!(note_name(0), "C-1");
    }
}
