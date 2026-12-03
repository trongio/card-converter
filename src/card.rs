//! Conversion between the number a USB RFID reader (keyboard wedge) types and
//! the number a Wiegand 26 door controller uses.
//!
//! The reader types decimal N = facility code followed by the card number
//! zero-padded to 5 digits, e.g. 14032152 = facility 140, card 32152.
//! The controller number is facility * 65536 + card (1 byte facility,
//! 2 bytes card); its hex form is the same 3 bytes, e.g. 8C7D98.

pub const MAX_FACILITY: u32 = 255;
pub const MAX_CARD: u32 = 65535;
pub const MAX_CONTROLLER: u32 = MAX_FACILITY << 16 | MAX_CARD; // 16777215, FFFFFF
const CARD_DIGITS: usize = 5;
const MAX_INPUT_LEN: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Empty,
    NotDigits,
    TooLong,
    BadNumber,
    OutOfRange,
}

/// A result that was computed but may not be right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// Fewer than 6 digits, so the facility/card split is a guess.
    Short,
    /// Facility above 255, impossible in Wiegand 26.
    FacilityRange,
    /// Card above 65535, impossible in Wiegand 26.
    CardRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Card {
    pub facility: u32,
    pub number: u32,
}

impl Card {
    pub fn new(facility: u32, number: u32) -> Self {
        Card { facility, number }
    }

    /// Controller / printed number: facility * 65536 + card.
    pub fn controller(self) -> u64 {
        self.facility as u64 * 65536 + self.number as u64
    }

    /// Controller number as 6 upper-case hex digits (3 bytes).
    pub fn hex(self) -> String {
        format!("{:06X}", self.controller())
    }

    /// What the USB reader types for this card (without Enter).
    pub fn reader(self) -> String {
        format!("{}{:05}", self.facility, self.number)
    }

    /// Whether the card fits Wiegand 26.
    #[cfg(test)]
    pub fn valid(self) -> bool {
        self.facility <= MAX_FACILITY && self.number <= MAX_CARD
    }
}

/// Drops spaces, tabs and line breaks (a reader sends Enter, a paste may
/// carry a newline).
fn clean(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '\r' | '\n' | '\u{a0}' | '\u{202f}'))
        .collect()
}

/// Parses what the USB reader typed. The last 5 digits are the card number,
/// the digits before them the facility code. A result with warnings is still
/// returned so it can be shown, but it is not trustworthy.
pub fn from_reader(input: &str) -> Result<(Card, Vec<Warning>), Error> {
    let s = clean(input);
    if s.is_empty() {
        return Err(Error::Empty);
    }
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::NotDigits);
    }
    if s.len() > MAX_INPUT_LEN {
        return Err(Error::TooLong);
    }
    let mut warns = Vec::new();
    let card = if s.len() <= CARD_DIGITS {
        warns.push(Warning::Short);
        Card::new(0, s.parse().unwrap())
    } else {
        let (f, n) = s.split_at(s.len() - CARD_DIGITS);
        Card::new(f.parse().unwrap(), n.parse().unwrap())
    };
    if card.facility > MAX_FACILITY {
        warns.push(Warning::FacilityRange);
    }
    if card.number > MAX_CARD {
        warns.push(Warning::CardRange);
    }
    Ok((card, warns))
}

/// Parses a controller number, decimal or hex, and splits it into facility
/// and card. Input is read as hex when it starts with 0x or #, ends with h,
/// or contains a letter A-F; otherwise as decimal. So an all-digit hex value
/// needs the 0x prefix.
pub fn from_controller(input: &str) -> Result<Card, Error> {
    let s = clean(input).to_ascii_lowercase();
    if s.is_empty() {
        return Err(Error::Empty);
    }
    if s.len() > MAX_INPUT_LEN + 2 {
        return Err(Error::TooLong);
    }
    let (digits, radix) = if let Some(r) = s.strip_prefix("0x") {
        (r, 16)
    } else if let Some(r) = s.strip_prefix('#') {
        (r, 16)
    } else if let Some(r) = s.strip_suffix('h') {
        (r, 16)
    } else if s.contains(|c: char| ('a'..='f').contains(&c)) {
        (s.as_str(), 16)
    } else {
        (s.as_str(), 10)
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        return Err(Error::BadNumber);
    }
    let n = u64::from_str_radix(digits, radix).map_err(|_| Error::OutOfRange)?;
    if n > MAX_CONTROLLER as u64 {
        return Err(Error::OutOfRange);
    }
    Ok(Card::new((n >> 16) as u32, (n & 0xFFFF) as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Verified on real cards from the field. The brief listed the hex of
    // 14130003 as 8D7531, but 9270579 is 0x8D7533 (30003 = 0x7533).
    const VECTORS: [(&str, u32, u32, u64, &str); 3] = [
        ("14032152", 140, 32152, 9207192, "8C7D98"),
        ("7062008", 70, 62008, 4649528, "46F238"),
        ("14130003", 141, 30003, 9270579, "8D7533"),
    ];

    #[test]
    fn reader_vectors() {
        for (reader, f, n, ctrl, hex) in VECTORS {
            let (c, warns) = from_reader(reader).unwrap();
            assert!(warns.is_empty(), "{reader}: {warns:?}");
            assert_eq!(c, Card::new(f, n), "{reader}");
            assert_eq!(c.controller(), ctrl, "{reader}");
            assert_eq!(c.hex(), hex, "{reader}");
            assert_eq!(c.reader(), reader, "{reader}");
        }
    }

    #[test]
    fn reverse_vectors() {
        for (reader, f, n, ctrl, hex) in VECTORS {
            let inputs = [
                ctrl.to_string(),
                hex.to_string(),
                hex.to_lowercase(),
                format!("0x{hex}"),
                format!("#{hex}"),
                format!("{hex}h"),
            ];
            for input in inputs {
                let c = from_controller(&input).unwrap_or_else(|e| panic!("{input}: {e:?}"));
                assert_eq!(c, Card::new(f, n), "{input}");
                assert_eq!(c.reader(), reader, "{input}");
            }
        }
    }

    #[test]
    fn padding_and_cleaning() {
        // A card below 10000 is zero padded by the reader.
        let (c, w) = from_reader("14000123").unwrap();
        assert_eq!((c, w.len()), (Card::new(140, 123), 0));
        assert_eq!(c.reader(), "14000123");
        // Enter and spaces from a paste.
        let (c, _) = from_reader(" 14032152\r\n").unwrap();
        assert_eq!(c.controller(), 9207192);
        // Six digits is the shortest input with no warning.
        let (c, w) = from_reader("100001").unwrap();
        assert_eq!((c, w.len()), (Card::new(1, 1), 0));
    }

    #[test]
    fn reader_bounds() {
        use Warning::*;
        let cases: [(&str, &[Warning], bool); 7] = [
            ("25565535", &[], true),
            ("00000", &[Short], true),
            ("32152", &[Short], true),
            ("25665535", &[FacilityRange], false),
            ("25565536", &[CardRange], false),
            ("99999999", &[FacilityRange, CardRange], false),
            ("99999", &[Short, CardRange], false),
        ];
        for (input, want, valid) in cases {
            let (c, w) = from_reader(input).unwrap();
            assert_eq!(w, want, "{input}");
            assert_eq!(c.valid(), valid, "{input}");
        }
        let (c, _) = from_reader("25565535").unwrap();
        assert_eq!((c.controller(), c.hex()), (MAX_CONTROLLER as u64, "FFFFFF".into()));
    }

    #[test]
    fn errors() {
        for (input, want) in [
            ("", Error::Empty),
            (" \r\n", Error::Empty),
            ("1403215a", Error::NotDigits),
            ("-14032152", Error::NotDigits),
            ("1234567890123", Error::TooLong),
        ] {
            assert_eq!(from_reader(input).unwrap_err(), want, "{input:?}");
        }
        for (input, want) in [
            ("", Error::Empty),
            ("0x", Error::BadNumber),
            ("8C7G98", Error::BadNumber),
            ("-5", Error::BadNumber),
            ("+5", Error::BadNumber),
            ("16777216", Error::OutOfRange),
            ("0x1000000", Error::OutOfRange),
            ("99999999999999", Error::OutOfRange),
            ("0xFFFFFFFFFFFFFFFFF", Error::TooLong),
        ] {
            assert_eq!(from_controller(input).unwrap_err(), want, "{input:?}");
        }
        assert!(from_controller("1000000").is_ok());
    }

    #[test]
    fn controller_bounds_and_round_trips() {
        let c = from_controller("16777215").unwrap();
        assert_eq!((c, c.reader()), (Card::new(255, 65535), "25565535".into()));
        let c = from_controller("0").unwrap();
        assert_eq!((c, c.hex()), (Card::new(0, 0), "000000".into()));
        for f in [0, 1, 127, 255] {
            for n in [0, 1, 9999, 10000, 65535] {
                let want = Card::new(f, n);
                assert_eq!(from_controller(&format!("0x{}", want.hex())), Ok(want));
                assert_eq!(from_controller(&want.controller().to_string()), Ok(want));
                if f > 0 {
                    assert_eq!(from_reader(&want.reader()), Ok((want, vec![])));
                }
            }
        }
    }
}
