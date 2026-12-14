use rmerge::{format_ranges, merge, parse_text};

#[test]
fn empty_input_has_no_ranges() {
    let parsed = parse_text("").unwrap();
    assert!(parsed.is_empty());
    assert!(merge(parsed).is_empty());
}

#[test]
fn comment_only_input_has_no_ranges() {
    let parsed = parse_text("# nothing here\n\n  # still nothing\n").unwrap();
    assert!(parsed.is_empty());
}

#[test]
fn empty_result_formats_to_empty_string() {
    assert_eq!(format_ranges(&[]), "");
}
