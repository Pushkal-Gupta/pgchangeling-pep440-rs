//! Arguments outside packaging's annotated types, which Python still takes: a
//! `prereleases` (or `installed`) flag that is not `True`, `False` or `None`, an item that
//! is a list or a dict, a dict where a list of texts or specifiers goes. Each expected
//! answer is what packaging 26.4 gave on Python 3.14.7 (the release-testing tapes in
//! `shadow/qa/` hold these calls and many more).

use pgchangeling_pep440::adapter::answer;
use pgchangeling_pep440::json::{self, Value};

fn ask(request: &str) -> Value {
    answer(&json::parse(request).expect("request"))
}

fn result(json_text: &str) -> Value {
    json::parse(&format!(r#"{{"result":{json_text}}}"#)).expect("expected value")
}

fn error(name: &str) -> Value {
    json::parse(&format!(r#"{{"error":"{name}"}}"#)).expect("expected error")
}

#[test]
fn a_falsy_flag_that_is_not_false_passes_the_is_false_tests() {
    // packaging tests `prereleases is False` in contains and filter_by_ranges, and its
    // truthiness in _apply_prereleases_filter: 0 is neither False nor None.
    let r = ask(r#"{"fn":"pep440:specifier_contains","args":[">=1.0","1.5a1",0],"kwargs":{}}"#);
    assert_eq!(r, result("true"));
    let r = ask(r#"{"fn":"pep440:specifier_contains","args":[">=1.0","1.5a1",false],"kwargs":{}}"#);
    assert_eq!(r, result("false"));
    let r =
        ask(r#"{"fn":"pep440:specifier_filter","args":[">=1.0",["1.0","1.5a1"],0],"kwargs":{}}"#);
    assert_eq!(r, result(r#"["1.0","1.5a1"]"#));
    let r =
        ask(r#"{"fn":"pep440:specifier_filter","args":["===1.0",["1.0","1.0a1"],0],"kwargs":{}}"#);
    assert_eq!(r, result(r#"["1.0"]"#));
    let r = ask(
        r#"{"fn":"pep440:specifier_set_contains","args":[">=1.0","1.5a1"],"kwargs":{"set_prereleases":0}}"#,
    );
    assert_eq!(r, result("true"));
    let r = ask(
        r#"{"fn":"pep440:specifier_set_contains","args":[">=1.0","1.5a1"],"kwargs":{"installed":"yes","set_prereleases":false}}"#,
    );
    assert_eq!(r, result("true"));
}

#[test]
fn a_flag_that_is_set_comes_back_as_given() {
    let r = ask(r#"{"fn":"pep440:specifier","args":["==1.0",0],"kwargs":{}}"#);
    assert_eq!(
        r,
        result(r#"{"str":"==1.0","operator":"==","version":"1.0","prereleases":0}"#)
    );
    let r = ask(r#"{"fn":"pep440:specifier_set","args":[">=1.0","x"],"kwargs":{}}"#);
    assert_eq!(r, result(r#"{"len":1,"str":">=1.0","prereleases":"x"}"#));
}

#[test]
fn list_and_dict_items_compare_by_their_python_repr() {
    let r = ask(r#"{"fn":"pep440:specifier_contains","args":["===['1.0']",["1.0"]],"kwargs":{}}"#);
    assert_eq!(r, result("true"));
    let r = ask(r#"{"fn":"pep440:specifier_contains","args":["===[]",[]],"kwargs":{}}"#);
    assert_eq!(r, result("true"));
    let r = ask(r#"{"fn":"pep440:specifier_contains","args":["==={'a':1}",{"a":1}],"kwargs":{}}"#);
    assert_eq!(r, result("false"));
    let r = ask(
        r#"{"fn":"pep440:specifier_set_filter","args":[">=1.0",[{},"1.0",["2.0"]]],"kwargs":{}}"#,
    );
    assert_eq!(r, result(r#"["1.0"]"#));
}

#[test]
fn a_dict_iterates_over_its_keys() {
    assert_eq!(
        ask(r#"{"fn":"pep440:sort","args":[{}],"kwargs":{}}"#),
        result("[]")
    );
    assert_eq!(
        ask(r#"{"fn":"pep440:sort","args":[{"1.0":1}],"kwargs":{}}"#),
        result(r#"["1.0"]"#)
    );
    assert_eq!(
        ask(r#"{"fn":"pep440:specifier_set","args":[{"a":1}],"kwargs":{}}"#),
        error("InvalidSpecifier")
    );
    assert_eq!(
        ask(r#"{"fn":"pep440:specifier_set","args":[{}],"kwargs":{}}"#),
        result(r#"{"len":0,"str":"","prereleases":null}"#)
    );
    assert_eq!(
        ask(r#"{"fn":"pep440:specifier","args":[{}],"kwargs":{}}"#),
        error("TypeError")
    );
    assert_eq!(
        ask(r#"{"fn":"pep440:specifier_set","args":[[{}]],"kwargs":{}}"#),
        error("TypeError")
    );
}
