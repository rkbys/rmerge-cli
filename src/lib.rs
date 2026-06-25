use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: i64,
    pub end: i64,
}

impl Range {
    pub fn new(start: i64, end: i64) -> Result<Self, ParseError> {
        if start > end {
            return Err(ParseError::Inverted { start, end });
        }
        Ok(Self { start, end })
    }

    pub fn len(&self) -> u128 {
        (self.end as i128 - self.start as i128 + 1) as u128
    }
}

impl fmt::Display for Range {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start == self.end {
            write!(f, "{}", self.start)
        } else {
            write!(f, "{}-{}", self.start, self.end)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    Malformed(String),
    Inverted { start: i64, end: i64 },
    Line { number: usize, detail: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "range is empty"),
            ParseError::Malformed(text) => write!(f, "not a number: {text}"),
            ParseError::Inverted { start, end } => {
                write!(f, "range starts after it ends: {start}-{end}")
            }
            ParseError::Line { number, detail } => write!(f, "line {number}: {detail}"),
        }
    }
}

impl std::error::Error for ParseError {}

fn parse_number(raw: &str) -> Result<i64, ParseError> {
    if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ParseError::Malformed(raw.to_string()));
    }
    raw.parse::<i64>()
        .map_err(|_| ParseError::Malformed(raw.to_string()))
}

pub fn parse_range(raw: &str) -> Result<Range, ParseError> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(ParseError::Empty);
    }
    match text.split_once('-') {
        Some((left, right)) => {
            let start = parse_number(left.trim())?;
            let end = parse_number(right.trim())?;
            Range::new(start, end)
        }
        None => {
            let value = parse_number(text)?;
            Range::new(value, value)
        }
    }
}

pub fn parse_text(input: &str) -> Result<Vec<Range>, ParseError> {
    let mut ranges = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let body = line.split('#').next().unwrap_or("").trim();
        if body.is_empty() {
            continue;
        }
        match parse_range(body) {
            Ok(range) => ranges.push(range),
            Err(err) => {
                return Err(ParseError::Line {
                    number: index + 1,
                    detail: err.to_string(),
                })
            }
        }
    }
    Ok(ranges)
}

pub fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_by_key(|range| (range.start, range.end));
    let mut merged: Vec<Range> = Vec::with_capacity(ranges.len());
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start <= last.end.saturating_add(1) => {
                if range.end > last.end {
                    last.end = range.end;
                }
            }
            _ => merged.push(range),
        }
    }
    merged
}

pub fn format_ranges(ranges: &[Range]) -> String {
    let mut out = String::new();
    for range in ranges {
        out.push_str(&range.to_string());
        out.push('\n');
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub input_count: usize,
    pub output_count: usize,
    pub covered_values: u128,
}

impl Summary {
    pub fn new(input: &[Range], output: &[Range]) -> Self {
        Self {
            input_count: input.len(),
            output_count: output.len(),
            covered_values: output.iter().map(Range::len).sum(),
        }
    }

    pub fn collapsed(&self) -> usize {
        self.input_count.saturating_sub(self.output_count)
    }
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ranges in, {} out, {} collapsed, {} values covered",
            self.input_count,
            self.output_count,
            self.collapsed(),
            self.covered_values
        )
    }
}
