use fancy_regex::Regex;
use thiserror::Error;

use std::num::{FloatErrorKind, ParseFloatError};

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
