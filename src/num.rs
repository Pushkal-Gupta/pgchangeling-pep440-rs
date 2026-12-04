//! Non-negative integers of any size, as the release, epoch, pre, post, dev and local
//! numbers of a version are in Python.

use std::cmp::Ordering;
use std::fmt;

use crate::Error;

/// Python refuses to convert a string of more than this many digits to an `int`
/// (`sys.get_int_max_str_digits()`, 4300 by default) and raises `ValueError`.
pub const MAX_STR_DIGITS: usize = 4300;

/// A non-negative integer of any size, kept as its decimal digits without leading zeros.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Num(String);

impl Num {
    /// Zero.
    #[must_use]
    pub fn zero() -> Num {
        Num("0".to_string())
    }

    /// Python's `int(digits)` for a string of ASCII digits: `ValueError` when it has more
    /// than [`MAX_STR_DIGITS`] digits, leading zeros included.
    pub fn parse(digits: &str) -> Result<Num, Error> {
        debug_assert!(digits.bytes().all(|b| b.is_ascii_digit()) && !digits.is_empty());
        if digits.len() > MAX_STR_DIGITS {
            return Err(Error::ValueError);
        }
        let trimmed = digits.trim_start_matches('0');
        Ok(Num(if trimmed.is_empty() {
            "0".to_string()
        } else {
            trimmed.to_string()
        }))
    }

    /// Whether this is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.0 == "0"
    }

    /// This number plus one.
    ///
    /// # Panics
    ///
    /// Never: the digits stay ASCII.
    #[must_use]
    pub fn succ(&self) -> Num {
        let mut digits = self.0.clone().into_bytes();
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            if digits[i] == b'9' {
                digits[i] = b'0';
            } else {
                digits[i] += 1;
                break;
            }
        }
        Num(String::from_utf8(digits).expect("ASCII digits"))
    }

    /// The decimal digits.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The value as a `u64`, when it fits.
    #[must_use]
    pub fn to_u64(&self) -> Option<u64> {
        self.0.parse().ok()
    }
}

impl From<u64> for Num {
    fn from(n: u64) -> Num {
        Num(n.to_string())
    }
}

impl Ord for Num {
    fn cmp(&self, other: &Num) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.cmp(&other.0))
    }
}

impl PartialOrd for Num {
    fn partial_cmp(&self, other: &Num) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_strips_leading_zeros_and_keeps_python_digit_limit() {
        assert_eq!(Num::parse("007").unwrap().as_str(), "7");
        assert_eq!(Num::parse("000").unwrap().as_str(), "0");
        assert!(Num::parse(&"1".repeat(4300)).is_ok());
        assert_eq!(Num::parse(&"0".repeat(4301)), Err(Error::ValueError));
    }

    #[test]
    fn order_and_successor() {
        let n = |s: &str| Num::parse(s).unwrap();
        assert!(n("9") < n("10"));
        assert!(n("123") > n("122"));
        assert_eq!(n("999").succ(), n("1000"));
        assert_eq!(n("0").succ(), n("1"));
        assert_eq!(n("129").succ(), n("130"));
    }
}
