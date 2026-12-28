use fancy_regex::Regex;
use thiserror::Error;

use std::{
    fmt::{self, Display, Formatter},
    num::{FloatErrorKind, ParseFloatError},
};

struct Category<'a> {
    name: &'a str,
    weight: f32,
    entries: Vec<Entry<'a>>,
}
impl Category<'_> {
    fn new<'a>(name: &'a str, weight: f32, entries: Vec<Entry<'a>>) -> Category<'a> {
        Category {
            name,
            weight,
            entries,
        }
    }

    fn count_entries(&self) -> usize {
        self.entries.len()
    }
}
impl Display for Category<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "CAT {} #w:{}", self.name, self.weight)?;

        for entry in &self.entries {
            write!(f, "\n - {}", entry.to_string())?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry<'a> {
    name: &'a str,
    weight: f32,
}
impl Entry<'_> {
    fn new(name: &str, weight: f32) -> Entry<'_> {
        Entry { name, weight }
    }
}

impl Display for Entry<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}  #weight:{}", self.name, self.weight)
    }
}

impl<'a> TryFrom<&'a str> for Entry<'a> {
    type Error = ParseWeightError<'a>;

    fn try_from(value: &'a str) -> Result<Entry<'a>, Self::Error> {
        let (name, raw_weight) = match value.replace("#weight:", "#w:").find("#w:") {
            Some(s) => (value[..s].trim(), value[s..].trim()),
            None => (value.trim(), "#w:1"),
        };
        let weight = parse_weight(raw_weight)?;

        Ok(Entry::new(name, weight))
    }
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum ParseWeightError<'a> {
    #[error("The weight `{0}` is invalid as such!")]
    InvalidWeight(&'a str),

    #[error("The weight `{0}` has an invalid float number!")]
    Invalid(&'a str),

    #[error("The weight `{0}` has an empty float number!")]
    Empty(&'a str),

    #[error("The weight `{0}` has an unknown error.")]
    Unknown(&'a str, FloatErrorKind),
}

impl<'a> ParseWeightError<'a> {
    fn from_error(err: ParseFloatError, source: &'a str) -> Self {
        match err.kind() {
            FloatErrorKind::Empty => ParseWeightError::Empty(source),
            FloatErrorKind::Invalid => ParseWeightError::Invalid(source),
            e => ParseWeightError::Unknown(source, e.clone()),
        }
    }
}

fn parse_weight(raw: &str) -> Result<f32, ParseWeightError<'_>> {
    let Some((_, raw_value)) = raw.split_once(":") else {
        return Err(ParseWeightError::InvalidWeight(raw));
    };
    match raw_value.trim().parse() {
        Ok(v) => Ok(v),
        Err(err) => Err(ParseWeightError::from_error(err, raw)),
    }
}

#[cfg(test)]
mod tests_for_entry {
    use super::*;

    #[test]
    fn build_simple_entry() {
        assert_eq!(Entry::try_from("name"), Ok(Entry::new("name", 1.0)));
    }

    #[test]
    fn to_string_from_simple_entry() {
        assert_eq!(
            Entry::new("name", 1.5).to_string(),
            "name #weight:1.5".to_string()
        );
    }

    #[test]
    fn build_entries_with_weights() {
        assert_eq!(Entry::try_from("name #w:5"), Ok(Entry::new("name", 5.0)));
    }

    #[test]
    fn build_tricky_entries() {
        assert_eq!(Entry::try_from("name#w"), Ok(Entry::new("name#w", 1.0)));
        assert_eq!(
            Entry::try_from("name#weight"),
            Ok(Entry::new("name#weight", 1.0))
        );
    }

    #[test]
    fn returning_error_with_many_weights() {
        assert!(Entry::try_from("name #w:1 #w:2").is_err());
    }
}

#[cfg(test)]
mod tests_for_weight {
    use super::*;

    #[test]
    fn parse_usual_weight() {
        assert_eq!(parse_weight("#weight:0"), Ok(0.0))
    }

    #[test]
    fn parse_usual_weight_with_space() {
        assert_eq!(parse_weight("#weight: 0"), Ok(0.0))
    }

    #[test]
    fn parse_short_weight() {
        assert_eq!(parse_weight("#w:1"), Ok(1.0))
    }

    #[test]
    fn parse_float_weight() {
        assert_eq!(parse_weight("#w:1.5"), Ok(1.5))
    }

    #[test]
    fn parse_tailless_float_weight() {
        assert_eq!(parse_weight("#w:1."), Ok(1.0))
    }

    #[test]
    fn parse_headless_float_weight() {
        assert_eq!(parse_weight("#w:.5"), Ok(0.5))
    }

    #[test]
    fn not_parse_weight_with_malformed_floats() {
        assert!(parse_weight("#w:0..5").is_err());
        assert!(parse_weight("#w:0:5").is_err());
        assert!(parse_weight("#w:0.5 a").is_err());
        assert!(parse_weight("#w:0.a").is_err());
    }
}
