//! `packaging.version`: parsing, normalising and ordering PEP 440 versions.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

use crate::num::Num;
use crate::{pyws, Error};

/// The kind of a pre-release, normalised: `alpha` is `a`, `beta` is `b`, and `c`, `pre`
/// and `preview` are `rc`. They sort in this order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum PreTag {
    A,
    B,
    Rc,
}

impl PreTag {
    /// The normalised letters: `"a"`, `"b"` or `"rc"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            PreTag::A => "a",
            PreTag::B => "b",
            PreTag::Rc => "rc",
        }
    }

    fn rank(self) -> i8 {
        match self {
            PreTag::A => 0,
            PreTag::B => 1,
            PreTag::Rc => 2,
        }
    }
}

/// One part of a local version label (`+ubuntu.1`): a number or lowercased text.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum LocalSegment {
    Int(Num),
    Str(String),
}

impl fmt::Display for LocalSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LocalSegment::Int(n) => write!(f, "{n}"),
            LocalSegment::Str(s) => f.write_str(s),
        }
    }
}

/// A parsed PEP 440 version, as `packaging.version.Version`.
///
/// Equality and order follow PEP 440, so `1.0 == 1.0.0` and `1.0.dev0 < 1.0a1 < 1.0`.
/// `to_string()` gives the normalised form, Python's `str(version)`.
#[derive(Clone, Debug)]
pub struct Version {
    pub(crate) epoch: Num,
    pub(crate) release: Vec<Num>,
    pub(crate) pre: Option<(PreTag, Num)>,
    pub(crate) post: Option<Num>,
    pub(crate) dev: Option<Num>,
    pub(crate) local: Option<Vec<LocalSegment>>,
}

/// Python's `packaging.version.parse(text)`, which is `Version(text)`.
pub fn parse(text: &str) -> Result<Version, Error> {
    Version::parse(text)
}

// --- the scanner -----------------------------------------------------------------------

/// What the version grammar matched, as text.
#[derive(Default, Debug)]
pub(crate) struct Parts<'a> {
    pub epoch: Option<&'a str>,
    pub release: Vec<&'a str>,
    pub pre: Option<(&'a str, Option<&'a str>)>,
    /// (letter, number); an implicit post release (`1.0-1`) has no letter.
    pub post: Option<(Option<&'a str>, Option<&'a str>)>,
    /// None: no dev part; `Some(None)`: `dev` without a number (it reads as 0).
    #[allow(clippy::option_option)]
    pub dev: Option<Option<&'a str>>,
    pub local: Option<&'a str>,
    pub wildcard: bool,
}

/// Which parts a grammar allows: the version pattern allows a local label; the `==` and
/// `!=` specifiers allow a local label or a trailing `.*`; `~=` needs two release parts.
#[derive(Clone, Copy)]
pub(crate) struct Grammar {
    pub local: bool,
    pub wildcard: bool,
    pub min_release: usize,
}

pub(crate) const VERSION_GRAMMAR: Grammar = Grammar {
    local: true,
    wildcard: false,
    min_release: 1,
};

const PRE_WORDS: [&str; 8] = ["alpha", "a", "beta", "b", "preview", "pre", "c", "rc"];
const POST_WORDS: [&str; 3] = ["post", "rev", "r"];

/// A cursor over the ASCII grammar. Each optional group either matches in full or leaves
/// the cursor where it was, and never gives back what it took: the possessive
/// quantifiers packaging's patterns use on Python 3.11.5 and later.
pub(crate) struct Scanner<'a> {
    src: &'a str,
    pub i: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(src: &'a str, i: usize) -> Scanner<'a> {
        Scanner { src, i }
    }

    fn peek(&self) -> Option<u8> {
        self.src.as_bytes().get(self.i).copied()
    }

    pub fn eat(&mut self, b: u8) -> bool {
        if self.peek() == Some(b) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn sep(&mut self) {
        if matches!(self.peek(), Some(b'.' | b'_' | b'-')) {
            self.i += 1;
        }
    }

    fn run(&mut self, ok: fn(u8) -> bool) -> Option<&'a str> {
        let start = self.i;
        while self.peek().is_some_and(ok) {
            self.i += 1;
        }
        (self.i > start).then(|| &self.src[start..self.i])
    }

    fn digits(&mut self) -> Option<&'a str> {
        self.run(|b| b.is_ascii_digit())
    }

    fn word(&mut self, w: &str) -> bool {
        let end = self.i + w.len();
        match self.src.as_bytes().get(self.i..end) {
            Some(got) if got.eq_ignore_ascii_case(w.as_bytes()) => {
                self.i = end;
                true
            }
            _ => false,
        }
    }

    fn first_word(&mut self, words: &[&'static str]) -> Option<&'a str> {
        let start = self.i;
        words
            .iter()
            .find(|w| self.word(w))
            .map(|_| &self.src[start..self.i])
    }

    /// The version grammar from the cursor: `v? (N!)? N(.N)* pre? post? dev? local?`,
    /// with the variations `g` asks for. None when the release is missing.
    pub fn version(&mut self, g: Grammar) -> Option<Parts<'a>> {
        let mut p = Parts::default();
        if matches!(self.peek(), Some(b'v' | b'V')) {
            self.i += 1;
        }
        let save = self.i;
        match self.digits() {
            Some(d) if self.eat(b'!') => p.epoch = Some(d),
            _ => self.i = save,
        }
        p.release.push(self.digits()?);
        loop {
            let save = self.i;
            if let (true, Some(d)) = (self.eat(b'.'), self.digits()) {
                p.release.push(d);
            } else {
                self.i = save;
                break;
            }
        }
        if p.release.len() < g.min_release {
            return None;
        }
        if g.wildcard && self.src.as_bytes().get(self.i..self.i + 2) == Some(b".*") {
            self.i += 2;
            p.wildcard = true;
            return Some(p);
        }
        // pre-release
        let save = self.i;
        self.sep();
        match self.first_word(&PRE_WORDS) {
            Some(letter) => {
                self.sep();
                p.pre = Some((letter, self.digits()));
            }
            None => self.i = save,
        }
        // post-release
        let save = self.i;
        let implicit = match (self.eat(b'-'), self.digits()) {
            (true, Some(d)) => Some(d),
            _ => None,
        };
        if let Some(d) = implicit {
            p.post = Some((None, Some(d)));
        } else {
            self.i = save;
            self.sep();
            match self.first_word(&POST_WORDS) {
                Some(letter) => {
                    self.sep();
                    p.post = Some((Some(letter), self.digits()));
                }
                None => self.i = save,
            }
        }
        // dev release
        let save = self.i;
        self.sep();
        if self.word("dev") {
            self.sep();
            p.dev = Some(self.digits());
        } else {
            self.i = save;
        }
        // local label
        if g.local {
            let save = self.i;
            let alnum = |b: u8| b.is_ascii_alphanumeric();
            if self.eat(b'+') && self.run(alnum).is_some() {
                let start = save + 1;
                loop {
                    let seg = self.i;
                    let sep = matches!(self.peek(), Some(b'.' | b'_' | b'-'));
                    if sep {
                        self.i += 1;
                    }
                    if !(sep && self.run(alnum).is_some()) {
                        self.i = seg;
                        break;
                    }
                }
                p.local = Some(&self.src[start..self.i]);
            } else {
                self.i = save;
            }
        }
        Some(p)
    }
}

fn normalize_pre(letter: &str) -> PreTag {
    match letter.to_ascii_lowercase().as_str() {
        "a" | "alpha" => PreTag::A,
        "b" | "beta" => PreTag::B,
        _ => PreTag::Rc, // rc, c, pre, preview
    }
}

impl Version {
    /// Python's `Version(text)`: `InvalidVersion` when `text` is not a PEP 440 version,
    /// `ValueError` when one of its numbers has more digits than Python converts.
    pub fn parse(text: &str) -> Result<Version, Error> {
        // packaging's fast path: only digits and dots.
        if text.bytes().all(|b| b == b'.' || b.is_ascii_digit()) {
            let parts: Vec<&str> = text.split('.').collect();
            if parts.iter().any(|p| p.is_empty()) {
                return Err(Error::InvalidVersion);
            }
            let release = parts
                .into_iter()
                .map(Num::parse)
                .collect::<Result<_, _>>()?;
            return Ok(Version {
                epoch: Num::zero(),
                release,
                pre: None,
                post: None,
                dev: None,
                local: None,
            });
        }
        let body = pyws::strip(text);
        let mut sc = Scanner::new(body, 0);
        let parts = sc.version(VERSION_GRAMMAR).ok_or(Error::InvalidVersion)?;
        if sc.i != body.len() {
            return Err(Error::InvalidVersion);
        }
        Version::from_parts(&parts)
    }

    pub(crate) fn from_parts(p: &Parts<'_>) -> Result<Version, Error> {
        let opt = |d: Option<&str>| d.map_or(Ok(Num::zero()), Num::parse);
        let epoch = opt(p.epoch)?;
        let release = p
            .release
            .iter()
            .map(|d| Num::parse(d))
            .collect::<Result<_, _>>()?;
        let pre = match p.pre {
            Some((letter, n)) => Some((normalize_pre(letter), opt(n)?)),
            None => None,
        };
        let post = match p.post {
            Some((_, n)) => Some(opt(n)?),
            None => None,
        };
        let dev = match p.dev {
            Some(n) => Some(opt(n)?),
            None => None,
        };
        let local = match p.local {
            Some(text) => Some(
                text.split(['.', '_', '-'])
                    .map(|part| {
                        if part.bytes().all(|b| b.is_ascii_digit()) {
                            Num::parse(part).map(LocalSegment::Int)
                        } else {
                            Ok(LocalSegment::Str(part.to_ascii_lowercase()))
                        }
                    })
                    .collect::<Result<_, _>>()?,
            ),
            None => None,
        };
        Ok(Version {
            epoch,
            release,
            pre,
            post,
            dev,
            local,
        })
    }

    /// The epoch (`1!2.0` has epoch 1); 0 when there is none.
    #[must_use]
    pub fn epoch(&self) -> &Num {
        &self.epoch
    }

    /// The release numbers, trailing zeros included.
    #[must_use]
    pub fn release(&self) -> &[Num] {
        &self.release
    }

    /// The pre-release kind and number.
    #[must_use]
    pub fn pre(&self) -> Option<(PreTag, &Num)> {
        self.pre.as_ref().map(|(t, n)| (*t, n))
    }

    /// The post-release number.
    #[must_use]
    pub fn post(&self) -> Option<&Num> {
        self.post.as_ref()
    }

    /// The development release number.
    #[must_use]
    pub fn dev(&self) -> Option<&Num> {
        self.dev.as_ref()
    }

    /// The local label, normalised (`"ubuntu.1"`).
    #[must_use]
    pub fn local(&self) -> Option<String> {
        self.local.as_ref().map(|segs| join(segs, "."))
    }

    /// The local label's parts.
    #[must_use]
    pub fn local_segments(&self) -> Option<&[LocalSegment]> {
        self.local.as_deref()
    }

    /// The version without its local label.
    #[must_use]
    pub fn public(&self) -> String {
        let s = self.to_string();
        match s.split_once('+') {
            Some((head, _)) => head.to_string(),
            None => s,
        }
    }

    /// Epoch and release only (`1!2.0` of `1!2.0rc1.post2+abc`).
    #[must_use]
    pub fn base_version(&self) -> String {
        let release = join(&self.release, ".");
        if self.epoch.is_zero() {
            release
        } else {
            format!("{}!{release}", self.epoch)
        }
    }

    /// Whether this is a pre-release or a development release.
    #[must_use]
    pub fn is_prerelease(&self) -> bool {
        self.dev.is_some() || self.pre.is_some()
    }

    /// Whether this is a post-release.
    #[must_use]
    pub fn is_postrelease(&self) -> bool {
        self.post.is_some()
    }

    /// Whether this is a development release.
    #[must_use]
    pub fn is_devrelease(&self) -> bool {
        self.dev.is_some()
    }

    /// The first release number.
    pub fn major(&self) -> Num {
        self.release.first().cloned().unwrap_or_else(Num::zero)
    }

    /// The second release number, or 0.
    pub fn minor(&self) -> Num {
        self.release.get(1).cloned().unwrap_or_else(Num::zero)
    }

    /// The third release number, or 0.
    pub fn micro(&self) -> Num {
        self.release.get(2).cloned().unwrap_or_else(Num::zero)
    }

    /// The version with trailing zeros dropped from the release, keeping one part.
    pub(crate) fn trim_release(&self) -> Version {
        let mut v = self.clone();
        while v.release.len() > 1 && v.release.last().is_some_and(Num::is_zero) {
            v.release.pop();
        }
        v
    }

    /// The sort key: packaging's `_cmpkey`.
    pub(crate) fn key(&self) -> Point {
        let mut end = self.release.len();
        while end > 0 && self.release[end - 1].is_zero() {
            end -= 1;
        }
        let release = self.release[..end].to_vec();
        let (pre_rank, pre_n) = match (&self.pre, &self.post, &self.dev) {
            (None, None, Some(_)) => (-1, Num::zero()),
            (None, _, _) => (3, Num::zero()),
            (Some((tag, n)), _, _) => (tag.rank(), n.clone()),
        };
        let suffix = Suffix {
            pre_rank,
            pre_n,
            post_rank: i8::from(self.post.is_some()),
            post_n: PostN::Fin(self.post.clone().unwrap_or_else(Num::zero)),
            dev_rank: i8::from(self.dev.is_none()),
            dev_n: self.dev.clone().unwrap_or_else(Num::zero),
        };
        let tail = match &self.local {
            None => Tail::None,
            Some(segs) => Tail::Local(
                segs.iter()
                    .map(|s| match s {
                        LocalSegment::Int(n) => LocalKey::Int(n.clone()),
                        LocalSegment::Str(t) => LocalKey::Str(t.clone()),
                    })
                    .collect(),
            ),
        };
        Point {
            epoch: self.epoch.clone(),
            release,
            suffix,
            tail,
        }
    }
}

fn join<T: fmt::Display>(items: &[T], sep: &str) -> String {
    items
        .iter()
        .map(std::string::ToString::to_string)
        .collect::<Vec<_>>()
        .join(sep)
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.epoch.is_zero() {
            write!(f, "{}!", self.epoch)?;
        }
        f.write_str(&join(&self.release, "."))?;
        if let Some((tag, n)) = &self.pre {
            write!(f, "{}{n}", tag.as_str())?;
        }
        if let Some(n) = &self.post {
            write!(f, ".post{n}")?;
        }
        if let Some(n) = &self.dev {
            write!(f, ".dev{n}")?;
        }
        if let Some(segs) = &self.local {
            write!(f, "+{}", join(segs, "."))?;
        }
        Ok(())
    }
}

impl std::str::FromStr for Version {
    type Err = Error;
    fn from_str(s: &str) -> Result<Version, Error> {
        Version::parse(s)
    }
}

/// A version's sort key, borrowed: the same order as [`Version::key`] without building
/// it, so comparing two versions allocates nothing.
pub(crate) struct KeyRef<'a> {
    epoch: &'a Num,
    release: &'a [Num],
    pre_rank: i8,
    pre_n: &'a Num,
    post_rank: i8,
    post_n: &'a Num,
    dev_rank: i8,
    dev_n: &'a Num,
    local: Option<&'a [LocalSegment]>,
}

static ZERO: std::sync::LazyLock<Num> = std::sync::LazyLock::new(Num::zero);

fn cmp_local(a: &LocalSegment, b: &LocalSegment) -> Ordering {
    match (a, b) {
        (LocalSegment::Str(x), LocalSegment::Str(y)) => x.cmp(y),
        (LocalSegment::Int(x), LocalSegment::Int(y)) => x.cmp(y),
        (LocalSegment::Str(_), LocalSegment::Int(_)) => Ordering::Less,
        (LocalSegment::Int(_), LocalSegment::Str(_)) => Ordering::Greater,
    }
}

impl KeyRef<'_> {
    pub(crate) fn cmp(&self, o: &KeyRef<'_>) -> Ordering {
        self.epoch
            .cmp(o.epoch)
            .then_with(|| self.release.cmp(o.release))
            .then_with(|| self.pre_rank.cmp(&o.pre_rank))
            .then_with(|| self.pre_n.cmp(o.pre_n))
            .then_with(|| self.post_rank.cmp(&o.post_rank))
            .then_with(|| self.post_n.cmp(o.post_n))
            .then_with(|| self.dev_rank.cmp(&o.dev_rank))
            .then_with(|| self.dev_n.cmp(o.dev_n))
            .then_with(|| match (self.local, o.local) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Less,
                (Some(_), None) => Ordering::Greater,
                (Some(a), Some(b)) => a
                    .iter()
                    .zip(b)
                    .map(|(x, y)| cmp_local(x, y))
                    .find(|c| c.is_ne())
                    .unwrap_or_else(|| a.len().cmp(&b.len())),
            })
    }

    /// Whether epoch and trimmed release are the same (packaging's `key[0]` and `key[1]`).
    pub(crate) fn same_release(&self, o: &KeyRef<'_>) -> bool {
        self.epoch == o.epoch && self.release == o.release
    }
}

impl Version {
    pub(crate) fn key_ref(&self) -> KeyRef<'_> {
        let mut end = self.release.len();
        while end > 0 && self.release[end - 1].is_zero() {
            end -= 1;
        }
        let (pre_rank, pre_n) = match (&self.pre, &self.post, &self.dev) {
            (None, None, Some(_)) => (-1, &*ZERO),
            (None, _, _) => (3, &*ZERO),
            (Some((tag, n)), _, _) => (tag.rank(), n),
        };
        KeyRef {
            epoch: &self.epoch,
            release: &self.release[..end],
            pre_rank,
            pre_n,
            post_rank: i8::from(self.post.is_some()),
            post_n: self.post.as_ref().unwrap_or(&ZERO),
            dev_rank: i8::from(self.dev.is_none()),
            dev_n: self.dev.as_ref().unwrap_or(&ZERO),
            local: self.local.as_deref(),
        }
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Version) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl Ord for Version {
    fn cmp(&self, other: &Version) -> Ordering {
        self.key_ref().cmp(&other.key_ref())
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Version) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for Version {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

// --- sort keys ---------------------------------------------------------------------------

/// A post-release number in a key; a boundary after every post-release uses infinity.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) enum PostN {
    Fin(Num),
    Inf,
}

/// packaging's six-number suffix: (pre rank, pre number, post rank, post number, dev
/// rank, dev number), compared in that order.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) struct Suffix {
    pub pre_rank: i8,
    pub pre_n: Num,
    pub post_rank: i8,
    pub post_n: PostN,
    pub dev_rank: i8,
    pub dev_n: Num,
}

/// A local label part in a key: text sorts before any number.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) enum LocalKey {
    Str(String),
    Int(Num),
}

/// What follows the suffix in a key. In Python these are the key's extra tuple items:
/// nothing; `()` ("just past" a version without a local label); the local label; the
/// local label then `()`; or `((inf, ""),)`, after every local label.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Tail {
    None,
    Ext,
    Local(Vec<LocalKey>),
    LocalExt(Vec<LocalKey>),
    AfterLocals,
}

impl Tail {
    fn rank(&self) -> u8 {
        match self {
            Tail::None => 0,
            Tail::Ext => 1,
            Tail::Local(_) | Tail::LocalExt(_) => 2,
            Tail::AfterLocals => 3,
        }
    }
}

impl Ord for Tail {
    fn cmp(&self, other: &Tail) -> Ordering {
        match (self, other) {
            (Tail::Local(a) | Tail::LocalExt(a), Tail::Local(b) | Tail::LocalExt(b)) => {
                let ext = |t: &Tail| matches!(t, Tail::LocalExt(_));
                a.cmp(b).then(ext(self).cmp(&ext(other)))
            }
            _ => self.rank().cmp(&other.rank()),
        }
    }
}

impl PartialOrd for Tail {
    fn partial_cmp(&self, other: &Tail) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A point on the version line: a version's key, or a boundary between versions.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) struct Point {
    pub epoch: Num,
    pub release: Vec<Num>,
    pub suffix: Suffix,
    pub tail: Tail,
}

/// A key with the two infinities an unbounded range end uses.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Key {
    NegInf,
    Fin(Point),
    PosInf,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> String {
        parse(text).unwrap().to_string()
    }

    #[test]
    fn normalises_spellings() {
        assert_eq!(s("1.0-RC.1"), "1.0rc1");
        assert_eq!(s("v1.0alpha"), "1.0a0");
        assert_eq!(s("1.0-1"), "1.0.post1");
        assert_eq!(s("1.0.r"), "1.0.post0");
        assert_eq!(s("1!01.002.dev"), "1!1.2.dev0");
        assert_eq!(s(" 1.0+Ubuntu-007 "), "1.0+ubuntu.7");
        assert_eq!(s("1.0preview2"), "1.0rc2");
    }

    #[test]
    fn rejects_what_python_rejects() {
        for bad in [
            "", "1.", ".1", "1..2", "1.0+", "1.0-", "1.0a1.*", "1.0+a..b", "\u{663}",
        ] {
            assert_eq!(parse(bad), Err(Error::InvalidVersion), "{bad:?}");
        }
        assert_eq!(
            parse(&format!("1.{}", "9".repeat(4301))),
            Err(Error::ValueError)
        );
        assert_eq!(
            parse(&format!("1..{}", "9".repeat(4301))),
            Err(Error::InvalidVersion)
        );
    }

    #[test]
    fn orders_as_pep_440() {
        let order = [
            "1.0.dev0",
            "1.0a1.dev1",
            "1.0a1",
            "1.0a1.post1",
            "1.0b1",
            "1.0rc1",
            "1.0",
            "1.0+abc",
            "1.0+abc.1",
            "1.0+1",
            "1.0.post1.dev1",
            "1.0.post1",
            "1.1",
            "1!0.1",
        ];
        for w in order.windows(2) {
            assert!(
                parse(w[0]).unwrap() < parse(w[1]).unwrap(),
                "{} < {}",
                w[0],
                w[1]
            );
        }
        assert_eq!(parse("1.0").unwrap(), parse("1.0.0.0").unwrap());
    }
}
