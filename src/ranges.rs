//! packaging's `_ranges`: each specifier as intervals on the version line, and the
//! intersection of a set's intervals.

use std::cmp::Ordering;

use crate::num::Num;
use crate::version::{Key, PostN, Tail, Version};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    /// After V and every V+local, before V.post0.
    AfterLocals,
    /// After every V.postN, before the next release.
    AfterPosts,
}

/// A point between two real versions, relative to `version`.
#[derive(Clone, Debug)]
pub(crate) struct Boundary {
    version: Version,
    kind: Kind,
    key: crate::version::Point,
}

impl Boundary {
    fn new(version: Version, kind: Kind) -> Boundary {
        let mut key = version.key();
        if kind == Kind::AfterPosts {
            key.suffix.post_rank = 1;
            key.suffix.post_n = PostN::Inf;
            key.suffix.dev_rank = 1;
            key.suffix.dev_n = Num::zero();
        }
        key.tail = Tail::AfterLocals;
        Boundary { version, kind, key }
    }

    /// The smallest real version above this boundary, when packaging knows it.
    fn successor(&self) -> Option<Version> {
        match self.kind {
            Kind::AfterLocals => Some(first_version_after_locals(&self.version)),
            Kind::AfterPosts => self.version.pre.as_ref().map(|(tag, n)| {
                let mut v = self.version.clone();
                v.pre = Some((*tag, n.succ()));
                v.post = None;
                v.dev = Some(Num::zero());
                v.local = None;
                v
            }),
        }
    }
}

/// A range end: a real version or a boundary.
#[derive(Clone, Debug)]
pub(crate) enum At {
    V(Version),
    B(Boundary),
}

impl At {
    fn key(&self) -> crate::version::Point {
        match self {
            At::V(v) => v.key(),
            At::B(b) => b.key.clone(),
        }
    }

    /// Python's `==` between the two: a version never equals a boundary.
    fn same(&self, other: &At) -> bool {
        match (self, other) {
            (At::V(_), At::V(_)) | (At::B(_), At::B(_)) => self.key() == other.key(),
            _ => false,
        }
    }
}

/// An interval end; `at: None` is unbounded and never inclusive.
#[derive(Clone, Debug)]
pub(crate) struct End {
    at: Option<At>,
    inclusive: bool,
}

impl End {
    fn new(at: Option<At>, inclusive: bool) -> End {
        let inclusive = at.is_some() && inclusive;
        End { at, inclusive }
    }

    fn unbounded() -> End {
        End {
            at: None,
            inclusive: false,
        }
    }

    /// Where versions start (lower) or stop (upper) matching this end.
    fn filter_key(&self, lower: bool) -> Key {
        match &self.at {
            None => {
                if lower {
                    Key::NegInf
                } else {
                    Key::PosInf
                }
            }
            Some(At::B(b)) => Key::Fin(b.key.clone()),
            Some(At::V(v)) => {
                let mut key = v.key();
                let just_past = if lower {
                    !self.inclusive
                } else {
                    self.inclusive
                };
                if just_past {
                    key.tail = match key.tail {
                        Tail::None => Tail::Ext,
                        Tail::Local(l) => Tail::LocalExt(l),
                        other => other,
                    };
                }
                Key::Fin(key)
            }
        }
    }
}

/// Order of lower ends: -inf first; at one point, an inclusive start comes first.
fn cmp_lower(a: &End, b: &End) -> Ordering {
    match (&a.at, &b.at) {
        (None, None) => Ordering::Equal,
        (None, _) => Ordering::Less,
        (_, None) => Ordering::Greater,
        (Some(x), Some(y)) => x.key().cmp(&y.key()).then(b.inclusive.cmp(&a.inclusive)),
    }
}

/// Order of upper ends: +inf last; at one point, an exclusive end comes first.
fn cmp_upper(a: &End, b: &End) -> Ordering {
    match (&a.at, &b.at) {
        (None, None) => Ordering::Equal,
        (None, _) => Ordering::Greater,
        (_, None) => Ordering::Less,
        (Some(x), Some(y)) => x.key().cmp(&y.key()).then(a.inclusive.cmp(&b.inclusive)),
    }
}

pub(crate) type Interval = (End, End);

pub(crate) fn full_range() -> Vec<Interval> {
    vec![(End::unbounded(), End::unbounded())]
}

static MIN_VERSION: std::sync::LazyLock<Version> =
    std::sync::LazyLock::new(|| Version::parse("0.dev0").expect("valid"));

fn min_version() -> &'static Version {
    &MIN_VERSION
}

fn first_version_after_locals(v: &Version) -> Version {
    let mut out = v.clone();
    out.local = None;
    if let Some(d) = &v.dev {
        out.dev = Some(d.succ());
    } else {
        out.post = Some(v.post.as_ref().map_or_else(Num::zero, Num::succ));
        out.dev = Some(Num::zero());
    }
    out
}

/// `1.2` -> `1.3.dev0`, with the epoch kept and nothing else.
fn next_prefix_dev0(v: &Version) -> Version {
    let mut release = v.release.clone();
    let last = release.pop().expect("a release has a part");
    release.push(last.succ());
    Version {
        epoch: v.epoch.clone(),
        release,
        pre: None,
        post: None,
        dev: Some(Num::zero()),
        local: None,
    }
}

/// `1.2` -> `1.2.dev0`.
fn base_dev0(v: &Version) -> Version {
    Version {
        epoch: v.epoch.clone(),
        release: v.release.clone(),
        pre: None,
        post: None,
        dev: Some(Num::zero()),
        local: None,
    }
}

/// Whether the interval holds no version.
fn range_is_empty(lower: &End, upper: &End) -> bool {
    let Some(up) = &upper.at else { return false };
    let Some(low) = &lower.at else {
        return !upper.inclusive && matches!(up, At::V(v) if v <= min_version());
    };
    if let At::B(b) = low {
        if let Some(next) = b.successor() {
            if matches!(up, At::V(v) if v.key() == next.key()) {
                return !upper.inclusive;
            }
            return up.key() < next.key();
        }
    }
    if low.same(up) {
        return !(lower.inclusive && upper.inclusive);
    }
    low.key() > up.key()
}

/// Intersect two sorted lists of disjoint intervals.
pub(crate) fn intersect(left: &[Interval], right: &[Interval]) -> Vec<Interval> {
    let mut out = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        let (ll, lu) = &left[i];
        let (rl, ru) = &right[j];
        // Python's max(left, right) keeps the left one unless the right is greater.
        let lower = if cmp_lower(rl, ll) == Ordering::Greater {
            rl
        } else {
            ll
        };
        let upper = if cmp_upper(ru, lu) == Ordering::Less {
            j += 1;
            ru
        } else {
            i += 1;
            lu
        };
        if !range_is_empty(lower, upper) {
            out.push((lower.clone(), upper.clone()));
        }
    }
    out
}

/// Sorted, disjoint intervals with the keys where each starts and stops matching.
#[derive(Clone, Debug)]
pub(crate) struct Bounds {
    edges: Vec<(Key, Key)>,
}

impl Bounds {
    pub(crate) fn new(intervals: &[Interval]) -> Bounds {
        Bounds {
            edges: intervals
                .iter()
                .map(|(l, u)| (l.filter_key(true), u.filter_key(false)))
                .collect(),
        }
    }

    /// Whether `v` lies in one of the intervals. packaging searches an index of interval
    /// starts, or of all ends, once a set has several intervals; on sorted, disjoint
    /// intervals every one of those searches gives this answer.
    pub(crate) fn contains(&self, v: &Version) -> bool {
        let key = Key::Fin(v.key());
        for (lower, upper) in &self.edges {
            if key < *lower {
                return false;
            }
            if key < *upper {
                return true;
            }
        }
        false
    }
}

fn wildcard(op: &str, base: &Version) -> Vec<Interval> {
    let lower = At::V(base_dev0(base));
    let upper = At::V(next_prefix_dev0(base));
    if op == "==" {
        return vec![(End::new(Some(lower), true), End::new(Some(upper), false))];
    }
    vec![
        (End::unbounded(), End::new(Some(lower), false)),
        (End::new(Some(upper), true), End::unbounded()),
    ]
}

fn standard(op: &str, v: &Version, has_local: bool) -> Vec<Interval> {
    let after_locals = || At::B(Boundary::new(v.clone(), Kind::AfterLocals));
    match op {
        ">=" => vec![(End::new(Some(At::V(v.clone())), true), End::unbounded())],
        "<=" => vec![(End::unbounded(), End::new(Some(after_locals()), true))],
        ">" => {
            if let Some(d) = &v.dev {
                let mut low = v.clone();
                low.dev = Some(d.succ());
                low.local = None;
                return vec![(End::new(Some(At::V(low)), true), End::unbounded())];
            }
            if let Some(p) = &v.post {
                let mut low = v.clone();
                low.post = Some(p.succ());
                low.dev = Some(Num::zero());
                low.local = None;
                return vec![(End::new(Some(At::V(low)), true), End::unbounded())];
            }
            let b = At::B(Boundary::new(v.clone(), Kind::AfterPosts));
            vec![(End::new(Some(b), false), End::unbounded())]
        }
        "<" => {
            let bound = if v.is_prerelease() {
                v.clone()
            } else {
                let mut b = v.clone();
                b.dev = Some(Num::zero());
                b.local = None;
                b
            };
            if &bound <= min_version() {
                return Vec::new();
            }
            vec![(End::unbounded(), End::new(Some(At::V(bound)), false))]
        }
        "~=" => {
            let mut prefix = v.clone();
            prefix.release.pop();
            vec![(
                End::new(Some(At::V(v.clone())), true),
                End::new(Some(At::V(next_prefix_dev0(&prefix))), false),
            )]
        }
        _ => {
            let upper = if has_local {
                At::V(v.clone())
            } else {
                after_locals()
            };
            if op == "==" {
                vec![(
                    End::new(Some(At::V(v.clone())), true),
                    End::new(Some(upper), true),
                )]
            } else {
                vec![
                    (End::unbounded(), End::new(Some(At::V(v.clone())), false)),
                    (End::new(Some(upper), false), End::unbounded()),
                ]
            }
        }
    }
}

/// The intervals of one specifier (`op`, its version text, the parsed version).
pub(crate) fn bounds_for_spec(op: &str, text: &str, v: &Version) -> Vec<Interval> {
    if text.ends_with(".*") {
        wildcard(op, v)
    } else {
        standard(op, v, text.contains('+'))
    }
}
