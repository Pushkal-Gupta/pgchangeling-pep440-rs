//! The PGchangeling adapter: one JSON request in, one JSON answer out.
//!
//! A request is `{"fn": "pep440:<name>", "args": [...], "kwargs": {...}}`, where `<name>`
//! is a function of `fuzz/pep440.py`, the module the tapes were recorded through. The
//! answer is `{"result": ...}` or `{"error": "<Python exception type>"}`; any JSON value
//! is taken as Python would take it. `{"unsupported": true}` answers only a request that
//! names no function of `fuzz/pep440.py`.

use crate::json::Value;
use crate::pyrepr;
use crate::{AsItem, Error, Item, Pre, Specifier, SpecifierSet, Version};

enum Fail {
    Py(Error),
    Unsupported,
}

impl From<Error> for Fail {
    fn from(e: Error) -> Fail {
        Fail::Py(e)
    }
}

type R<T> = Result<T, Fail>;

/// Answer one request line with one answer line (without the newline).
#[must_use]
pub fn answer_line(line: &str) -> String {
    match crate::json::parse(line) {
        Ok(req) => answer(&req).to_string(),
        Err(_) => r#"{"unsupported":true}"#.to_string(),
    }
}

/// Answer one parsed request.
pub fn answer(req: &Value) -> Value {
    let name = req.get("fn").and_then(Value::as_str).unwrap_or("");
    let args = match req.get("args") {
        Some(Value::Arr(a)) => a.as_slice(),
        _ => &[],
    };
    let kwargs = match req.get("kwargs") {
        Some(Value::Obj(k)) => k.as_slice(),
        _ => &[],
    };
    let out = match name.strip_prefix("pep440:") {
        Some(f) => call(f, args, kwargs),
        None => Err(Fail::Unsupported),
    };
    match out {
        Ok(v) => Value::Obj(vec![("result".into(), v)]),
        Err(Fail::Py(e)) => Value::Obj(vec![("error".into(), Value::Str(e.py_name().into()))]),
        Err(Fail::Unsupported) => Value::Obj(vec![("unsupported".into(), Value::Bool(true))]),
    }
}

/// Bind arguments to parameters as Python does; parameters after `required` default to
/// None. Any mismatch is a `TypeError`.
fn bind(
    params: &[&str],
    required: usize,
    args: &[Value],
    kwargs: &[(String, Value)],
) -> R<Vec<Value>> {
    if args.len() > params.len() {
        return Err(Error::TypeError.into());
    }
    let mut slots: Vec<Option<Value>> = args.iter().cloned().map(Some).collect();
    slots.resize(params.len(), None);
    for (k, v) in kwargs {
        let i = params
            .iter()
            .position(|p| p == k)
            .ok_or(Fail::Py(Error::TypeError))?;
        if slots[i].is_some() {
            return Err(Error::TypeError.into());
        }
        slots[i] = Some(v.clone());
    }
    slots
        .into_iter()
        .enumerate()
        .map(|(i, s)| match s {
            Some(v) => Ok(v),
            None if i >= required => Ok(Value::Null),
            None => Err(Error::TypeError.into()),
        })
        .collect()
}

/// Python's `bool(value)`.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Num(n) => n.parse::<f64>() != Ok(0.0),
        Value::Str(s) => !s.is_empty(),
        Value::Arr(a) => !a.is_empty(),
        Value::Obj(m) => !m.is_empty(),
    }
}

/// A `prereleases` or `installed` argument as packaging sees it (see [`Pre`]).
fn flag(v: &Value) -> Pre {
    match v {
        Value::Null => Pre::Unset,
        Value::Bool(false) => Pre::False,
        other if truthy(other) => Pre::True,
        _ => Pre::Falsy,
    }
}

/// The `prereleases` property: the value given when it is not None (packaging returns it
/// as is), else what the library works out.
fn echo(given: &Value, computed: Option<bool>) -> Value {
    match given {
        Value::Null => opt(computed),
        v => v.clone(),
    }
}

/// Python's `Version(value)`: anything that is not a string is an `InvalidVersion`.
fn version_of(v: &Value) -> R<Version> {
    match v {
        Value::Str(s) => Ok(Version::parse(s)?),
        _ => Err(Error::InvalidVersion.into()),
    }
}

fn is_int(n: &str) -> bool {
    !n.contains(['.', 'e', 'E'])
}

/// An item as `fuzz/pep440.py`'s `_item` builds it.
fn item(v: &Value) -> R<Item> {
    match v {
        Value::Str(s) => Ok(Item::Str(s.clone())),
        Value::Num(n) if is_int(n) => {
            Ok(Item::Other(if n == "-0" { "0".into() } else { n.clone() }))
        }
        Value::Bool(b) => Ok(Item::Other(if *b { "True" } else { "False" }.into())),
        Value::Null => Ok(Item::Other("None".into())),
        Value::Obj(m) if m.len() == 1 && m[0].0 == "Version" => {
            Ok(Item::Version(version_of(&m[0].1)?))
        }
        // A float, a list or a dict never parses as a version; `===` compares its str().
        other => Ok(Item::Other(pyrepr::repr(other))),
    }
}

/// Iterating a value as Python's `for x in value` would: a list, a string's characters,
/// a dict's keys; None, numbers and booleans are not iterable.
fn iterate(v: &Value) -> R<Vec<Value>> {
    match v {
        Value::Arr(a) => Ok(a.clone()),
        Value::Str(s) => Ok(s.chars().map(|c| Value::Str(c.to_string())).collect()),
        Value::Obj(m) => Ok(m.iter().map(|(k, _)| Value::Str(k.clone())).collect()),
        _ => Err(Error::TypeError.into()),
    }
}

fn spec_text(v: &Value) -> R<&str> {
    match v {
        Value::Str(s) => Ok(s),
        _ => Err(Error::TypeError.into()),
    }
}

fn spec_set(v: &Value, prereleases: Pre) -> R<SpecifierSet> {
    match v {
        Value::Str(s) => Ok(SpecifierSet::with_pre(s, prereleases)?),
        other => {
            let mut specs = Vec::new();
            for s in iterate(other)? {
                specs.push(Specifier::new(spec_text(&s)?, None)?);
            }
            Ok(SpecifierSet::from_parsed_pre(specs, prereleases))
        }
    }
}

fn opt(b: Option<bool>) -> Value {
    b.map_or(Value::Null, Value::Bool)
}

fn num(n: &crate::Num) -> Value {
    Value::Num(n.to_string())
}

/// An item that remembers its place in the request.
struct At(usize, Item);

impl AsItem for At {
    fn as_item(&self) -> crate::ItemRef<'_> {
        self.1.as_item()
    }
}

fn items(v: &Value) -> R<(Vec<Value>, Vec<At>)> {
    let raw = iterate(v)?;
    let parsed = raw
        .iter()
        .enumerate()
        .map(|(i, x)| Ok(At(i, item(x)?)))
        .collect::<R<_>>()?;
    Ok((raw, parsed))
}

/// The chosen items as the shim returns them: as given, a Version as its normal form.
fn picked(raw: &[Value], chosen: &[&At]) -> Value {
    Value::Arr(
        chosen
            .iter()
            .map(|At(i, x)| match x {
                Item::Version(v) => Value::Obj(vec![("Version".into(), Value::Str(v.to_string()))]),
                _ => raw[*i].clone(),
            })
            .collect(),
    )
}

// One arm per function of fuzz/pep440.py, in its order, so the two read side by side.
#[allow(clippy::too_many_lines)]
fn call(name: &str, args: &[Value], kwargs: &[(String, Value)]) -> R<Value> {
    match name {
        "version" => {
            let a = bind(&["text"], 1, args, kwargs)?;
            let v = version_of(&a[0])?;
            let s = |x: String| Value::Str(x);
            Ok(Value::Obj(vec![
                ("str".into(), s(v.to_string())),
                ("public".into(), s(v.public())),
                ("base_version".into(), s(v.base_version())),
                ("epoch".into(), num(v.epoch())),
                (
                    "release".into(),
                    Value::Arr(v.release().iter().map(num).collect()),
                ),
                (
                    "pre".into(),
                    v.pre().map_or(Value::Null, |(t, n)| {
                        Value::Arr(vec![Value::Str(t.as_str().into()), num(n)])
                    }),
                ),
                ("post".into(), v.post().map_or(Value::Null, num)),
                ("dev".into(), v.dev().map_or(Value::Null, num)),
                ("local".into(), v.local().map_or(Value::Null, Value::Str)),
                ("is_prerelease".into(), Value::Bool(v.is_prerelease())),
                ("is_postrelease".into(), Value::Bool(v.is_postrelease())),
                ("is_devrelease".into(), Value::Bool(v.is_devrelease())),
                ("major".into(), num(&v.major())),
                ("minor".into(), num(&v.minor())),
                ("micro".into(), num(&v.micro())),
            ]))
        }
        "compare" => {
            let a = bind(&["a", "b"], 2, args, kwargs)?;
            let (x, y) = (version_of(&a[0])?, version_of(&a[1])?);
            let c = match x.cmp(&y) {
                std::cmp::Ordering::Less => "-1",
                std::cmp::Ordering::Equal => "0",
                std::cmp::Ordering::Greater => "1",
            };
            Ok(Value::Num(c.into()))
        }
        "sort" => {
            let a = bind(&["texts"], 1, args, kwargs)?;
            let mut vs = iterate(&a[0])?
                .iter()
                .map(version_of)
                .collect::<R<Vec<_>>>()?;
            vs.sort();
            Ok(Value::Arr(
                vs.iter().map(|v| Value::Str(v.to_string())).collect(),
            ))
        }
        "specifier" => {
            let a = bind(&["spec", "prereleases"], 1, args, kwargs)?;
            let s = Specifier::with_pre(spec_text(&a[0])?, flag(&a[1]))?;
            Ok(Value::Obj(vec![
                ("str".into(), Value::Str(s.to_string())),
                ("operator".into(), Value::Str(s.operator().into())),
                ("version".into(), Value::Str(s.version().into())),
                ("prereleases".into(), echo(&a[1], s.prereleases()?)),
            ]))
        }
        "specifier_contains" => {
            let a = bind(
                &["spec", "item", "prereleases", "spec_prereleases"],
                2,
                args,
                kwargs,
            )?;
            let s = Specifier::with_pre(spec_text(&a[0])?, flag(&a[3]))?;
            let it = item(&a[1])?;
            Ok(Value::Bool(s.contains_pre(&it, flag(&a[2]))?))
        }
        "specifier_filter" => {
            let a = bind(
                &["spec", "items", "prereleases", "spec_prereleases"],
                2,
                args,
                kwargs,
            )?;
            let s = Specifier::with_pre(spec_text(&a[0])?, flag(&a[3]))?;
            let (raw, all) = items(&a[1])?;
            let chosen = s.filter_pre(&all, flag(&a[2]))?;
            Ok(picked(&raw, &chosen))
        }
        "specifier_set" => {
            let a = bind(&["specs", "prereleases"], 1, args, kwargs)?;
            let pre = flag(&a[1]);
            let set = spec_set(&a[0], pre)?;
            let len = set.len();
            let text = set.to_string_checked()?;
            // Python's str() leaves the set holding its sorted, de-duplicated specifiers,
            // and the prereleases property then walks those.
            let canon = set.canonical()?.into_iter().cloned().collect();
            let after = SpecifierSet::from_parsed_pre(canon, pre);
            Ok(Value::Obj(vec![
                ("len".into(), Value::Num(len.to_string())),
                ("str".into(), Value::Str(text)),
                ("prereleases".into(), echo(&a[1], after.prereleases()?)),
            ]))
        }
        "specifier_set_contains" => {
            let a = bind(
                &[
                    "specs",
                    "item",
                    "prereleases",
                    "installed",
                    "set_prereleases",
                ],
                2,
                args,
                kwargs,
            )?;
            let set = spec_set(&a[0], flag(&a[4]))?;
            let it = item(&a[1])?;
            Ok(Value::Bool(set.contains_pre(
                &it,
                flag(&a[2]),
                flag(&a[3]),
            )?))
        }
        "specifier_set_filter" => {
            let a = bind(
                &["specs", "items", "prereleases", "set_prereleases"],
                2,
                args,
                kwargs,
            )?;
            let set = spec_set(&a[0], flag(&a[3]))?;
            let (raw, all) = items(&a[1])?;
            let chosen = set.filter_pre(&all, flag(&a[2]))?;
            Ok(picked(&raw, &chosen))
        }
        "specifier_eq" => {
            let a = bind(&["spec", "other"], 2, args, kwargs)?;
            let s = Specifier::new(spec_text(&a[0])?, None)?;
            let other = match operand(&a[1])? {
                Operand::Spec(o) => o,
                // Python parses a string; text that is not a specifier is unequal.
                Operand::Str(t) => match Specifier::new(&t, None) {
                    Ok(o) => o,
                    Err(Error::InvalidSpecifier) => return Ok(Value::Bool(false)),
                    Err(e) => return Err(e.into()),
                },
                Operand::Version(_) | Operand::Other => return Ok(Value::Bool(false)),
            };
            Ok(Value::Bool(s.equals(&other)?))
        }
        "version_le" => {
            let (x, y) = version_pair(args, kwargs)?;
            Ok(Value::Arr(vec![Value::Bool(x <= y), Value::Bool(y <= x)]))
        }
        "version_ge" => {
            let (x, y) = version_pair(args, kwargs)?;
            Ok(Value::Arr(vec![Value::Bool(x >= y), Value::Bool(y >= x)]))
        }
        "version_hash" => {
            let a = bind(&["a", "b"], 2, args, kwargs)?;
            let (x, y) = (version_of(&a[0])?, version_of(&a[1])?);
            // The order of fuzz/pep440.py: x twice, then the comparison, then y.
            let first = hash_of(&x);
            let again = hash_of(&x);
            let equal = x == y;
            let other = hash_of(&y);
            Ok(Value::Obj(vec![
                ("stable".into(), Value::Bool(first == again)),
                ("equal".into(), Value::Bool(equal)),
                (
                    "hash_agrees".into(),
                    if equal {
                        Value::Bool(first == other)
                    } else {
                        Value::Null
                    },
                ),
            ]))
        }
        _ => Err(Fail::Unsupported),
    }
}

/// The other operand of `==`, `<=` and `>=`, as `fuzz/pep440.py`'s `_operand` builds it.
enum Operand {
    Spec(Specifier),
    Version(Version),
    Str(String),
    Other,
}

fn operand(v: &Value) -> R<Operand> {
    match v {
        Value::Obj(m) if m.len() == 1 && m[0].0 == "Specifier" => {
            Ok(Operand::Spec(Specifier::new(spec_text(&m[0].1)?, None)?))
        }
        Value::Obj(m) if m.len() == 1 && m[0].0 == "Version" => {
            Ok(Operand::Version(version_of(&m[0].1)?))
        }
        Value::Str(s) => Ok(Operand::Str(s.clone())),
        _ => Ok(Operand::Other),
    }
}

/// Both versions of `version_le` and `version_ge`: Python refuses `<=` and `>=` between a
/// Version and anything else with a `TypeError`.
fn version_pair(args: &[Value], kwargs: &[(String, Value)]) -> R<(Version, Version)> {
    let a = bind(&["a", "b"], 2, args, kwargs)?;
    let x = version_of(&a[0])?;
    match operand(&a[1])? {
        Operand::Version(y) => Ok((x, y)),
        _ => Err(Error::TypeError.into()),
    }
}

/// A hash of the version; only compared with other hashes, never returned.
fn hash_of(v: &Version) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}
