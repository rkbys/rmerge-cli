use rmerge::{format_ranges, merge, parse_range, parse_text, Range, Summary};

fn ranges(pairs: &[(i64, i64)]) -> Vec<Range> {
    pairs
        .iter()
        .map(|&(start, end)| Range::new(start, end).unwrap())
        .collect()
}

#[test]
fn parses_single_value_as_one_wide_range() {
    let range = parse_range("42").unwrap();
    assert_eq!(range.start, 42);
    assert_eq!(range.end, 42);
}

#[test]
fn parses_spaced_pair() {
    let range = parse_range(" 2200 - 2210 ").unwrap();
    assert_eq!(range, Range::new(2200, 2210).unwrap());
}

#[test]
fn rejects_inverted_range() {
    assert!(parse_range("20-10").is_err());
}

#[test]
fn rejects_non_numeric_text() {
    assert!(parse_range("host:22").is_err());
}

#[test]
fn skips_comments_and_blank_lines() {
    let input = "# ssh tunnels\n\n2200-2210\n  # note\n3000\n";
    let parsed = parse_text(input).unwrap();
    assert_eq!(parsed, ranges(&[(2200, 2210), (3000, 3000)]));
}

#[test]
fn reports_line_number_for_bad_input() {
    let err = parse_text("10-20\noops\n").unwrap_err();
    assert!(err.to_string().starts_with("line 2:"));
}

#[test]
fn merges_overlapping_ranges() {
    let merged = merge(ranges(&[(2205, 2220), (2200, 2210), (3000, 3000)]));
    assert_eq!(merged, ranges(&[(2200, 2220), (3000, 3000)]));
}

#[test]
fn merges_adjacent_ranges() {
    let merged = merge(ranges(&[(21, 30), (10, 20)]));
    assert_eq!(merged, ranges(&[(10, 30)]));
}

#[test]
fn keeps_gaps() {
    let merged = merge(ranges(&[(1, 2), (5, 6), (10, 10)]));
    assert_eq!(merged, ranges(&[(1, 2), (5, 6), (10, 10)]));
}

#[test]
fn formats_one_range_per_line() {
    let text = format_ranges(&ranges(&[(1, 1), (5, 9)]));
    assert_eq!(text, "1\n5-9\n");
}

#[test]
fn summary_counts_collapsed_ranges() {
    let input = ranges(&[(1, 3), (2, 4), (9, 9)]);
    let output = merge(input.clone());
    let summary = Summary::new(&input, &output);
    assert_eq!(summary.input_count, 3);
    assert_eq!(summary.output_count, 2);
    assert_eq!(summary.collapsed(), 1);
    assert_eq!(summary.covered_values, 5);
}
