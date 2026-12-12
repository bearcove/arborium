//! Go highlighting tests.
//!
//! When several patterns capture the same node, the one with the highest
//! pattern_index wins. These tests check that the generic identifier captures
//! in highlights.scm don't override the more specific call and definition
//! captures.

#![cfg(feature = "lang-go")]

use arborium::Highlighter;
use arborium_highlight::Span;
use indoc::indoc;

/// Get all spans that cover a specific text
fn get_spans_for_text<'a>(spans: &'a [Span], source: &str, text: &str) -> Vec<&'a Span> {
    let Some(pos) = source.find(text) else {
        return vec![];
    };
    let start = pos as u32;
    let end = (pos + text.len()) as u32;

    spans
        .iter()
        .filter(|s| s.start <= start && s.end >= end)
        .collect()
}

/// Get the winning capture for a specific text position (highest pattern_index)
fn get_winning_capture<'a>(spans: &'a [Span], source: &str, text: &str) -> Option<&'a str> {
    let matching = get_spans_for_text(spans, source, text);
    matching
        .into_iter()
        .max_by_key(|s| s.pattern_index)
        .map(|s| s.capture.as_str())
}

const SOURCE: &str = indoc! {r#"
    package main

    import "fmt"

    func run(cfg Config) error {
        result := compute()
        fmt.Println(result, cfg.Timeout)
        return nil
    }

    func (s *server) Handle() {}
"#};

fn spans() -> Vec<Span> {
    let mut highlighter = Highlighter::new();
    highlighter.highlight_spans("go", SOURCE).unwrap()
}

#[test]
fn test_method_call_is_function_method() {
    let spans = spans();
    assert_eq!(
        get_winning_capture(&spans, SOURCE, "Println"),
        Some("function.method"),
        "the selector in a call should be a method call, not a property"
    );
}

#[test]
fn test_method_declaration_name_is_function_method() {
    let spans = spans();
    assert_eq!(
        get_winning_capture(&spans, SOURCE, "Handle"),
        Some("function.method")
    );
}

#[test]
fn test_function_call_and_declaration_are_function() {
    let spans = spans();
    assert_eq!(
        get_winning_capture(&spans, SOURCE, "compute"),
        Some("function")
    );
    assert_eq!(get_winning_capture(&spans, SOURCE, "run"), Some("function"));
}

#[test]
fn test_field_access_and_identifiers_keep_generic_captures() {
    let spans = spans();
    assert_eq!(
        get_winning_capture(&spans, SOURCE, "Timeout"),
        Some("property")
    );
    assert_eq!(
        get_winning_capture(&spans, SOURCE, "result"),
        Some("variable")
    );
    assert_eq!(get_winning_capture(&spans, SOURCE, "Config"), Some("type"));
}
