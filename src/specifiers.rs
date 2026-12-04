//! `packaging.specifiers`: `Specifier` and `SpecifierSet`, their parsing, `contains` and
//! `filter`.

use std::borrow::Cow;
use std::fmt;

use std::sync::OnceLock;

use crate::ranges::{self, Bounds, Interval};
use crate::version::{Grammar, Scanner, Version};
use crate::{pyws, Error};

// --- items ---------------------------------------------------------------------------------

/// What `contains` and `filter` accept, as Python sees it: a string, a `Version`, or any
/// other value, which never parses as a version and is known only by its `str()`.
#[derive(Clone, Copy, Debug)]
pub enum ItemRef<'a> {
    Str(&'a str),
    Version(&'a Version),
    /// A value that is neither a string nor a `Version` (a number, `True`, `None`), given
    /// as Python's `str()` of it. Only `===` can match one.
    Other(&'a str),
}

/// An owned [`ItemRef`].
#[derive(Clone, Debug)]
pub enum Item {
    Str(String),
    Version(Version),
    Other(String),
}

/// Anything `contains` and `filter` take: `&str`, `String`, `Version` or `Item`.
pub trait AsItem {
    fn as_item(&self) -> ItemRef<'_>;
}

impl AsItem for str {
    fn as_item(&self) -> ItemRef<'_> {
        ItemRef::Str(self)
    }
}

impl<T: AsItem + ?Sized> AsItem for &T {
    fn as_item(&self) -> ItemRef<'_> {
        (**self).as_item()
    }
}

impl AsItem for String {
    fn as_item(&self) -> ItemRef<'_> {
        ItemRef::Str(self)
    }
}

impl AsItem for Version {
    fn as_item(&self) -> ItemRef<'_> {
        ItemRef::Version(self)
    }
}

impl AsItem for Item {
    fn as_item(&self) -> ItemRef<'_> {
        match self {
            Item::Str(s) => ItemRef::Str(s),
            Item::Version(v) => ItemRef::Version(v),
            Item::Other(s) => ItemRef::Other(s),
        }
    }
}

impl AsItem for ItemRef<'_> {
    fn as_item(&self) -> ItemRef<'_> {
        *self
    }
}

/// packaging's `coerce_version`: the item as a Version, or None when it is not one.
fn coerce(item: ItemRef<'_>) -> Result<Option<Cow<'_, Version>>, Error> {
    match item {
        ItemRef::Version(v) => Ok(Some(Cow::Borrowed(v))),
        ItemRef::Str(s) => match Version::parse(s) {
            Ok(v) => Ok(Some(Cow::Owned(v))),
            Err(Error::InvalidVersion) => Ok(None),
            Err(e) => Err(e),
        },
        ItemRef::Other(_) => Ok(None),
    }
}

/// Python's `str(item)`.
fn py_str(item: ItemRef<'_>) -> Cow<'_, str> {
    match item {
        ItemRef::Str(s) | ItemRef::Other(s) => Cow::Borrowed(s),
        ItemRef::Version(v) => Cow::Owned(v.to_string()),
    }
}

// --- the prereleases argument -------------------------------------------------------------

/// A `prereleases` (or `installed`) argument with the meaning Python gives any value.
///
/// packaging annotates these as `bool | None`, and Rust callers pass `Option<bool>`, which
/// converts to `Unset`, `True` and `False`. Python takes any value, though, and packaging
/// tests it three ways: `is None`, `is False` and truthiness. A truthy value that is not
/// `True` (`1`, `"x"`) answers all three as `True` does, so it is `True` here. A falsy
/// value that is not `False` (`0`, `""`, `[]`) is `Falsy`: it is neither `None` nor
/// `False`, so the `is False` tests let pre-releases through, while the truthiness tests
/// drop them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pre {
    /// `None`: packaging's default rules.
    Unset,
    /// `True`, or any other truthy value.
    True,
    /// `False` itself.
    False,
    /// A falsy value that is not `False` and not `None`.
    Falsy,
}

impl From<Option<bool>> for Pre {
    fn from(b: Option<bool>) -> Pre {
        match b {
            None => Pre::Unset,
            Some(true) => Pre::True,
            Some(false) => Pre::False,
        }
    }
}

impl Pre {
    /// Python's `value is None`.
    fn is_unset(self) -> bool {
        self == Pre::Unset
    }

    /// Python's `value is False`.
    fn is_false(self) -> bool {
        self == Pre::False
    }

    /// Python's `bool(value)`.
    fn truthy(self) -> bool {
        self == Pre::True
    }

    /// As an `Option<bool>`, with `Falsy` read as false.
    fn as_option(self) -> Option<bool> {
        match self {
            Pre::Unset => None,
            Pre::True => Some(true),
            Pre::False | Pre::Falsy => Some(false),
        }
    }
}

fn resolve_prereleases(configured: Pre, autodetected: Option<bool>) -> Pre {
    match configured {
        Pre::Unset if autodetected == Some(true) => Pre::True,
        c => c,
    }
}

/// PEP 440's default: pre-releases only when there is no final release; items that are
/// not versions come out with the finals.
fn pep440_filter_prereleases<T: AsItem>(
    items: &[T],
    picked: &[usize],
) -> Result<Vec<usize>, Error> {
    let mut out = Vec::new();
    let mut all_nonfinal = Vec::new();
    let mut arbitrary = Vec::new();
    let mut found_final = false;
    for &i in picked {
        match coerce(items[i].as_item())? {
            None => {
                if found_final {
                    out.push(i);
                } else {
                    arbitrary.push(i);
                    all_nonfinal.push(i);
                }
            }
            Some(v) if !v.is_prerelease() => {
                if !found_final {
                    out.append(&mut arbitrary);
                    found_final = true;
                }
                out.push(i);
            }
            Some(_) => {
                if !found_final {
                    all_nonfinal.push(i);
                }
            }
        }
    }
    if !found_final {
        out.extend(all_nonfinal);
    }
    Ok(out)
}

fn apply_prereleases_filter<T: AsItem>(
    items: &[T],
    picked: Vec<usize>,
    prereleases: Pre,
) -> Result<Vec<usize>, Error> {
    if prereleases.is_unset() {
        return pep440_filter_prereleases(items, &picked);
    }
    if prereleases.truthy() {
        return Ok(picked);
    }
    // False, or a falsy value that is not False: drop the pre-releases.
    let mut out = Vec::new();
    for i in picked {
        match coerce(items[i].as_item())? {
            Some(v) if v.is_prerelease() => {}
            _ => out.push(i),
        }
    }
    Ok(out)
}

/// packaging's `filter_by_ranges`, without a key function.
fn filter_by_ranges<T: AsItem>(
    bounds: &Bounds,
    items: &[T],
    prereleases: Pre,
) -> Result<Vec<usize>, Error> {
    let mut out = Vec::new();
    let mut buffer = Vec::new();
    let mut found_final = false;
    for (i, item) in items.iter().enumerate() {
        let Some(v) = coerce(item.as_item())? else {
            continue;
        };
        if prereleases.is_false() && v.is_prerelease() {
            continue;
        }
        if !bounds.contains(&v) {
            continue;
        }
        if !prereleases.is_unset() {
            out.push(i);
        } else if !v.is_prerelease() {
            found_final = true;
            out.push(i);
        } else if !found_final {
            buffer.push(i);
        }
    }
    if prereleases.is_unset() && !found_final {
        out.extend(buffer);
    }
    Ok(out)
}

fn pick<T>(items: &[T], picked: Vec<usize>) -> Vec<&T> {
    picked.into_iter().map(|i| &items[i]).collect()
}

// --- Specifier -----------------------------------------------------------------------------

/// One version specifier, as `packaging.specifiers.Specifier` (`>=1.0`, `==1.4.*`,
/// `~=2.2`, `===foo`).
#[derive(Clone, Debug)]
pub struct Specifier {
    op: &'static str,
    version: String,
    prereleases: Pre,
    /// The spec's version, parsed once: packaging parses it lazily, and this holds the
    /// same answer (or error) for the places that read it.
    parsed: Result<Option<Version>, Error>,
    /// The intervals, built on first use as packaging caches them.
    bounds: OnceLock<Result<Bounds, Error>>,
}

const OPERATORS: [&str; 8] = ["===", "~=", "==", "!=", "<=", ">=", "<", ">"];

/// Whether `spec` matches packaging's specifier pattern (surrounding whitespace allowed).
fn is_valid_specifier(spec: &str) -> bool {
    let body = pyws::strip(spec);
    if let Some(rest) = body.strip_prefix("===") {
        let rest = rest.trim_start_matches(pyws::is_space);
        return !rest.is_empty()
            && rest
                .chars()
                .all(|c| !pyws::is_space(c) && c != ';' && c != ')');
    }
    let (op, grammar) = if body.starts_with("==") || body.starts_with("!=") {
        (
            2,
            Grammar {
                local: true,
                wildcard: true,
                min_release: 1,
            },
        )
    } else if body.starts_with("~=") {
        (
            2,
            Grammar {
                local: false,
                wildcard: false,
                min_release: 2,
            },
        )
    } else if body.starts_with("<=") || body.starts_with(">=") {
        (
            2,
            Grammar {
                local: false,
                wildcard: false,
                min_release: 1,
            },
        )
    } else if body.starts_with('<') || body.starts_with('>') {
        (
            1,
            Grammar {
                local: false,
                wildcard: false,
                min_release: 1,
            },
        )
    } else {
        return false;
    };
    let mut start = op;
    while let Some(c) = body[start..].chars().next().filter(|c| pyws::is_space(*c)) {
        start += c.len_utf8();
    }
    let mut sc = Scanner::new(body, start);
    sc.version(grammar).is_some() && sc.i == body.len()
}

impl Specifier {
    /// Python's `Specifier(spec, prereleases)`: `InvalidSpecifier` when `spec` is not one.
    pub fn new(spec: &str, prereleases: Option<bool>) -> Result<Specifier, Error> {
        Specifier::with_pre(spec, prereleases.into())
    }

    /// [`Specifier::new`] with a `prereleases` value as Python takes it (see [`Pre`]).
    ///
    /// # Panics
    ///
    /// Never: a valid specifier starts with one of the operators.
    pub fn with_pre(spec: &str, prereleases: Pre) -> Result<Specifier, Error> {
        if !is_valid_specifier(spec) {
            return Err(Error::InvalidSpecifier);
        }
        let spec = pyws::strip(spec);
        let op = OPERATORS
            .iter()
            .find(|op| spec.starts_with(**op))
            .expect("validated");
        let version = pyws::strip(&spec[op.len()..]).to_string();
        let text = if *op == "===" {
            version.as_str()
        } else {
            version.strip_suffix(".*").unwrap_or(&version)
        };
        let parsed = coerce(ItemRef::Str(text)).map(|v| v.map(Cow::into_owned));
        Ok(Specifier {
            op,
            version,
            prereleases,
            parsed,
            bounds: OnceLock::new(),
        })
    }

    /// The operator, such as `">="`.
    pub fn operator(&self) -> &str {
        self.op
    }

    /// The version text as written, such as `"1.0.*"`.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The prerelease setting given to `new`, without autodetection (`Falsy` reads as
    /// false).
    pub fn prereleases_setting(&self) -> Option<bool> {
        self.prereleases.as_option()
    }

    /// The spec's version, without a trailing `.*`; None when it does not parse (`===`).
    fn spec_version(&self) -> Result<Option<&Version>, Error> {
        self.parsed.as_ref().map(Option::as_ref).map_err(|e| *e)
    }

    fn require_spec_version(&self) -> Result<&Version, Error> {
        self.spec_version()?.ok_or(Error::AssertionError)
    }

    /// Python's `Specifier.prereleases`: the setting, or whether the spec implies
    /// pre-releases.
    /// A setting given as `Falsy` reads as false.
    pub fn prereleases(&self) -> Result<Option<bool>, Error> {
        if !self.prereleases.is_unset() {
            return Ok(self.prereleases.as_option());
        }
        if self.op == "!=" || (self.op == "==" && self.version.ends_with(".*")) {
            return Ok(Some(false));
        }
        Ok(self
            .spec_version()?
            .map(super::version::Version::is_prerelease))
    }

    /// The (operator, version) pair two equal specifiers share.
    fn canonical(&self) -> Result<(&'static str, String), Error> {
        if self.op == "===" || self.version.ends_with(".*") {
            return Ok((self.op, self.version.clone()));
        }
        let v = self.require_spec_version()?;
        let text = if self.op == "~=" {
            v.to_string()
        } else {
            v.trim_release().to_string()
        };
        Ok((self.op, text))
    }

    /// Whether two specifiers are equal as Python's `==` sees them (prereleases ignored).
    pub fn equals(&self, other: &Specifier) -> Result<bool, Error> {
        Ok(self.canonical()? == other.canonical()?)
    }

    fn intervals(&self) -> Result<Vec<Interval>, Error> {
        if self.op == "===" {
            return Ok(ranges::full_range());
        }
        Ok(ranges::bounds_for_spec(
            self.op,
            &self.version,
            self.require_spec_version()?,
        ))
    }

    fn bounds(&self) -> Result<&Bounds, Error> {
        self.bounds
            .get_or_init(|| self.intervals().map(|i| Bounds::new(&i)))
            .as_ref()
            .map_err(|e| *e)
    }

    /// Python's `Specifier.contains(item, prereleases)`.
    pub fn contains(&self, item: impl AsItem, prereleases: Option<bool>) -> Result<bool, Error> {
        self.contains_pre(item, prereleases.into())
    }

    /// [`Specifier::contains`] with a `prereleases` value as Python takes it.
    pub fn contains_pre(&self, item: impl AsItem, prereleases: Pre) -> Result<bool, Error> {
        let item = item.as_item();
        if self.op == "===" {
            return Ok(!self.filter_pre(&[item], prereleases)?.is_empty());
        }
        let Some(parsed) = coerce(item)? else {
            return Ok(false);
        };
        let prereleases = match prereleases {
            Pre::Unset => resolve_prereleases(self.prereleases, self.prereleases()?),
            p => p,
        };
        if prereleases.is_false() && parsed.is_prerelease() {
            return Ok(false);
        }
        if let Some(m) = fast_match(self, &parsed)? {
            return Ok(m);
        }
        Ok(self.bounds()?.contains(&parsed))
    }

    /// Python's `list(Specifier.filter(items, prereleases))`.
    pub fn filter<'a, T: AsItem>(
        &self,
        items: &'a [T],
        prereleases: Option<bool>,
    ) -> Result<Vec<&'a T>, Error> {
        self.filter_pre(items, prereleases.into())
    }

    /// [`Specifier::filter`] with a `prereleases` value as Python takes it.
    pub fn filter_pre<'a, T: AsItem>(
        &self,
        items: &'a [T],
        prereleases: Pre,
    ) -> Result<Vec<&'a T>, Error> {
        let prereleases = match prereleases {
            Pre::Unset => resolve_prereleases(self.prereleases, self.prereleases()?),
            p => p,
        };
        if self.op == "===" {
            let spec = pyws::lower(&self.version);
            let picked = (0..items.len())
                .filter(|&i| pyws::lower(&py_str(items[i].as_item())) == spec)
                .collect();
            return Ok(pick(
                items,
                apply_prereleases_filter(items, picked, prereleases)?,
            ));
        }
        Ok(pick(
            items,
            filter_by_ranges(self.bounds()?, items, prereleases)?,
        ))
    }
}

impl fmt::Display for Specifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.op, self.version)
    }
}

impl std::str::FromStr for Specifier {
    type Err = Error;
    fn from_str(s: &str) -> Result<Specifier, Error> {
        Specifier::new(s, None)
    }
}

/// packaging's `_fast_match`: the simple operators without building intervals; None when
/// the interval path must decide.
fn fast_match(spec: &Specifier, parsed: &Version) -> Result<Option<bool>, Error> {
    let op = spec.op;
    if parsed.local.is_some() || op == "~=" || op == "===" || spec.version.ends_with(".*") {
        return Ok(None);
    }
    let sv = spec.require_spec_version()?;
    let (key, spec_key) = (parsed.key_ref(), sv.key_ref());
    let c = key.cmp(&spec_key);
    let answer = match op {
        ">=" => Some(c.is_ge()),
        "<=" => Some(c.is_le()),
        "==" => Some(c.is_eq()),
        "!=" => Some(c.is_ne()),
        _ if !key.same_release(&spec_key) => Some(if op == "<" { c.is_lt() } else { c.is_gt() }),
        "<" => {
            if sv.pre.is_some() || sv.dev.is_some() {
                Some(c.is_lt())
            } else if sv.post.is_none() {
                Some(false)
            } else {
                None
            }
        }
        _ => {
            if sv.dev.is_some() || sv.post.is_some() {
                Some(c.is_gt())
            } else {
                Some(c.is_gt() && parsed.pre != sv.pre)
            }
        }
    };
    Ok(answer)
}

// --- SpecifierSet --------------------------------------------------------------------------

/// A set of specifiers that must all hold, as `packaging.specifiers.SpecifierSet`
/// (`">=1.0, !=1.3.*, <2"`).
#[derive(Clone, Debug)]
pub struct SpecifierSet {
    specs: Vec<Specifier>,
    has_arbitrary: bool,
    prereleases: Pre,
    bounds: OnceLock<Result<Bounds, Error>>,
}

impl SpecifierSet {
    /// Python's `SpecifierSet(text, prereleases)`: comma-separated specifiers.
    pub fn new(specifiers: &str, prereleases: Option<bool>) -> Result<SpecifierSet, Error> {
        SpecifierSet::with_pre(specifiers, prereleases.into())
    }

    /// [`SpecifierSet::new`] with a `prereleases` value as Python takes it (see [`Pre`]).
    pub fn with_pre(specifiers: &str, prereleases: Pre) -> Result<SpecifierSet, Error> {
        let specs = specifiers
            .split(',')
            .map(pyws::strip)
            .filter(|s| !s.is_empty())
            .map(|s| Specifier::new(s, None))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(SpecifierSet {
            specs,
            has_arbitrary: specifiers.contains("==="),
            prereleases,
            bounds: OnceLock::new(),
        })
    }

    /// Python's `SpecifierSet([...], prereleases)`: each string parsed as a `Specifier`.
    pub fn from_specifiers<S: AsRef<str>>(
        specifiers: &[S],
        prereleases: Option<bool>,
    ) -> Result<SpecifierSet, Error> {
        let specs = specifiers
            .iter()
            .map(|s| Specifier::new(s.as_ref(), None))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(SpecifierSet::from_parsed(specs, prereleases))
    }

    /// A set of already parsed specifiers, each keeping its own prerelease setting.
    #[must_use]
    pub fn from_parsed(specs: Vec<Specifier>, prereleases: Option<bool>) -> SpecifierSet {
        SpecifierSet::from_parsed_pre(specs, prereleases.into())
    }

    /// [`SpecifierSet::from_parsed`] with a `prereleases` value as Python takes it.
    #[must_use]
    pub fn from_parsed_pre(specs: Vec<Specifier>, prereleases: Pre) -> SpecifierSet {
        let has_arbitrary = specs.iter().any(|s| s.op == "===");
        SpecifierSet {
            specs,
            has_arbitrary,
            prereleases,
            bounds: OnceLock::new(),
        }
    }

    /// The specifiers, in the order given.
    pub fn specifiers(&self) -> &[Specifier] {
        &self.specs
    }

    /// Python's `len()`: the number of specifiers given, duplicates included.
    pub fn len(&self) -> usize {
        self.specs.len()
    }

    /// Whether the set has no specifiers.
    pub fn is_empty(&self) -> bool {
        self.specs.is_empty()
    }

    /// Python's `SpecifierSet.prereleases`. A setting given as `Falsy` reads as false.
    pub fn prereleases(&self) -> Result<Option<bool>, Error> {
        Ok(self.prereleases_pre()?.as_option())
    }

    /// Python's `SpecifierSet.prereleases`, keeping a `Falsy` setting.
    fn prereleases_pre(&self) -> Result<Pre, Error> {
        if !self.prereleases.is_unset() {
            return Ok(self.prereleases);
        }
        for s in &self.specs {
            if s.prereleases()? == Some(true) {
                return Ok(Pre::True);
            }
        }
        Ok(Pre::Unset)
    }

    /// The specifiers sorted by their text, equal ones (as `Specifier::equals`) dropped.
    pub fn canonical(&self) -> Result<Vec<&Specifier>, Error> {
        if self.specs.len() <= 1 {
            return Ok(self.specs.iter().collect());
        }
        let mut sorted: Vec<&Specifier> = self.specs.iter().collect();
        sorted.sort_by_cached_key(std::string::ToString::to_string);
        let mut seen = Vec::new();
        let mut out = Vec::new();
        for s in sorted {
            let c = s.canonical()?;
            if !seen.contains(&c) {
                seen.push(c);
                out.push(s);
            }
        }
        Ok(out)
    }

    /// Python's `str(spec_set)`: `ValueError` or `AssertionError` when a specifier's
    /// version cannot be read while removing duplicates.
    pub fn to_string_checked(&self) -> Result<String, Error> {
        Ok(self
            .canonical()?
            .iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
            .join(","))
    }

    fn bounds(&self) -> Result<&Bounds, Error> {
        self.bounds
            .get_or_init(|| self.intervals().map(|i| Bounds::new(&i)))
            .as_ref()
            .map_err(|e| *e)
    }

    fn intervals(&self) -> Result<Vec<Interval>, Error> {
        let mut specs = self.specs.iter();
        let mut out = specs.next().expect("a non-empty set").intervals()?;
        for s in specs {
            out = ranges::intersect(&out, &s.intervals()?);
            if out.is_empty() {
                break;
            }
        }
        Ok(out)
    }

    /// Python's `SpecifierSet.contains(item, prereleases, installed)`.
    pub fn contains(
        &self,
        item: impl AsItem,
        prereleases: Option<bool>,
        installed: Option<bool>,
    ) -> Result<bool, Error> {
        self.contains_pre(item, prereleases.into(), installed.into())
    }

    /// [`SpecifierSet::contains`] with `prereleases` and `installed` as Python takes them.
    pub fn contains_pre(
        &self,
        item: impl AsItem,
        prereleases: Pre,
        installed: Pre,
    ) -> Result<bool, Error> {
        let item = item.as_item();
        let is_version = matches!(item, ItemRef::Version(_));
        let version = coerce(item)?;
        let mut prereleases = prereleases;
        if installed.truthy() && version.as_ref().is_some_and(|v| v.is_prerelease()) {
            prereleases = Pre::True;
        }
        if let Some(v) = &version {
            if !self.has_arbitrary && !self.specs.is_empty() {
                if (v.pre.is_some() || v.dev.is_some())
                    && (prereleases.is_false()
                        || (prereleases.is_unset() && self.prereleases.is_false()))
                {
                    return Ok(false);
                }
                let mut all_fast = true;
                for spec in &self.specs {
                    match fast_match(spec, v)? {
                        None => {
                            all_fast = false;
                            break;
                        }
                        Some(false) => return Ok(false),
                        Some(true) => {}
                    }
                }
                if all_fast {
                    return Ok(true);
                }
                return Ok(self.bounds()?.contains(v));
            }
        }
        let check = match &version {
            Some(v) if !self.has_arbitrary || is_version => ItemRef::Version(v),
            _ => item,
        };
        Ok(!self.filter_pre(&[check], prereleases)?.is_empty())
    }

    /// Python's `list(SpecifierSet.filter(items, prereleases))`.
    pub fn filter<'a, T: AsItem>(
        &self,
        items: &'a [T],
        prereleases: Option<bool>,
    ) -> Result<Vec<&'a T>, Error> {
        self.filter_pre(items, prereleases.into())
    }

    /// [`SpecifierSet::filter`] with a `prereleases` value as Python takes it.
    pub fn filter_pre<'a, T: AsItem>(
        &self,
        items: &'a [T],
        prereleases: Pre,
    ) -> Result<Vec<&'a T>, Error> {
        let mut prereleases = prereleases;
        if prereleases.is_unset() {
            prereleases = self.prereleases_pre()?;
        }
        let all: Vec<usize> = (0..items.len()).collect();
        if self.specs.is_empty() {
            return Ok(pick(
                items,
                apply_prereleases_filter(items, all, prereleases)?,
            ));
        }
        if self.has_arbitrary {
            let mut picked = Vec::new();
            'items: for i in all {
                for s in &self.specs {
                    if !s.contains_pre(items[i].as_item(), Pre::True)? {
                        continue 'items;
                    }
                }
                picked.push(i);
            }
            return Ok(pick(
                items,
                apply_prereleases_filter(items, picked, prereleases)?,
            ));
        }
        Ok(pick(
            items,
            filter_by_ranges(self.bounds()?, items, prereleases)?,
        ))
    }
}

impl std::str::FromStr for SpecifierSet {
    type Err = Error;
    fn from_str(s: &str) -> Result<SpecifierSet, Error> {
        SpecifierSet::new(s, None)
    }
}
