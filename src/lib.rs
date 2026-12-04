//! A Rust port of the version and specifier rules of Python's
//! [packaging](https://pypi.org/project/packaging/) 26.4 (`packaging.version` and
//! `packaging.specifiers`), proved by replaying calls recorded from the Python original.
//!
//! The names follow Python's: [`Version`] (with [`parse`]), [`Specifier`] and
//! [`SpecifierSet`], and the errors are the exceptions Python raises ([`Error`]).
//!
//! ```
//! use pgchangeling_pep440::{parse, SpecifierSet};
//!
//! let v = parse("1.0-RC.1").unwrap();
//! assert_eq!(v.to_string(), "1.0rc1");
//! assert!(v.is_prerelease());
//! assert!(parse("1.0") == parse("1.0.0"));
//!
//! let spec = SpecifierSet::new(">=1.0, !=1.3.*", None).unwrap();
//! assert!(spec.contains("1.2", None, None).unwrap());
//! assert!(!spec.contains("1.3.4", None, None).unwrap());
//! assert_eq!(spec.to_string_checked().unwrap(), "!=1.3.*,>=1.0");
//! let picked = spec.filter(&["0.9", "1.1", "1.3.1", "2.0a1"], None).unwrap();
//! assert_eq!(picked, [&"1.1"]);
//! ```

// Static analysis runs as `cargo clippy --all-targets -- -D warnings -W clippy::pedantic`.
// The one pedantic lint allowed crate-wide: every fallible function returns this crate's
// `Error`, whose variants each say when Python raises that exception, so a per-function
// `# Errors` section would repeat it.
#![allow(clippy::missing_errors_doc)]

use std::fmt;

mod num;
mod pyrepr;
mod pyws;
mod ranges;
mod specifiers;
mod version;

#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

#[doc(hidden)]
pub mod adapter;
#[doc(hidden)]
pub mod json;

pub use num::{Num, MAX_STR_DIGITS};
pub use specifiers::{AsItem, Item, ItemRef, Pre, Specifier, SpecifierSet};
pub use version::{parse, LocalSegment, PreTag, Version};

/// The exception Python would raise, by type.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Error {
    /// `packaging.version.InvalidVersion`: the text is not a PEP 440 version.
    InvalidVersion,
    /// `packaging.specifiers.InvalidSpecifier`: the text is not a version specifier.
    InvalidSpecifier,
    /// `ValueError`: a number in the version has more digits than Python converts to an
    /// `int` (see [`MAX_STR_DIGITS`]).
    ValueError,
    /// `TypeError`: an argument of the wrong type (only reachable through the adapter).
    TypeError,
    /// `AssertionError`: a specifier whose version packaging accepts as a specifier but
    /// cannot parse as a version.
    AssertionError,
}

impl Error {
    /// The Python exception's type name.
    #[must_use]
    pub fn py_name(self) -> &'static str {
        match self {
            Error::InvalidVersion => "InvalidVersion",
            Error::InvalidSpecifier => "InvalidSpecifier",
            Error::ValueError => "ValueError",
            Error::TypeError => "TypeError",
            Error::AssertionError => "AssertionError",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.py_name())
    }
}

impl std::error::Error for Error {}
