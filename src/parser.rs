use fancy_regex::Regex;
use thiserror::Error;

use rand::distr::weighted::WeightedIndex;
use rand::prelude::*;

use std::fmt::{self, Display, Formatter};
use std::num::{FloatErrorKind, ParseFloatError};

macro_rules! is_str_equal {
    ($text_1:expr ; $text_2:expr) => {
        $text_1.to_lowercase().trim() == $text_2.to_lowercase().trim()
    };
}

fn clean(target: &str) -> String {
    let no_coments = Regex::new(r"(?s)#\*.*?\*#")
        .unwrap()
        .replace_all(target, "");
    let single_newlines = Regex::new(r"(?:\r?\n[ \t]*){2,}")
        .unwrap()
        .replace_all(&no_coments, "\n");
    Regex::new(r"[\t ]+")
        .unwrap()
        .replace_all(&single_newlines, " ")
        .into_owned()
}
fn rename_ignores(target: &str) -> String {
    target
        .replace("#...", "#w:0")
        .replace("#ignored", "#w:0")
        .replace("#ignoring", "#w:0")
        .replace("#ignore", "#w:0")
}

fn is_next_indented(next_line: &str) -> Option<&str> {
    if next_line.starts_with(" - ") {
        next_line.strip_prefix(" - ")
    } else {
        None
    }
}

#[derive(Debug, Default, Clone)]
pub enum Scope {
    #[default]
    Global,
    Just(String),
    Many(Vec<String>),
}
impl From<Vec<String>> for Scope {
    fn from(value: Vec<String>) -> Self {
        if value.len() < 1 {
            Scope::Global
        } else if value.len() == 1 {
            Scope::Just(value.get(0).unwrap().to_string())
        } else {
            Scope::Many(value)
        }
    }
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum RaffleError {
    #[error("All the entries in the category are set to ignore!")]
    AllEntriesIgnored,

    #[error("The entries list is empty!")]
    EmptyEntryList,

    #[error("The category {0} does not exist!")]
    UnexistingCategoryError(String),
}

#[derive(Debug, Clone)]
pub struct Raffle {
    title: String,
    message: String,
    scope: Scope,
    content: Vec<Category>,
}
impl Default for Raffle {
    fn default() -> Self {
        Self {
            title: String::from("Simple Raffle"),
            message: String::from("{WINNER}"),
            scope: Scope::default(),
            content: Vec::new(),
        }
    }
}
impl Raffle {
    // pub fn to_file(path: &str) -> Result<(), &str> { ... }
    pub fn from_str(source: &str) -> Result<Raffle, Box<dyn std::error::Error>> {
        let mut new_raffle = Raffle::default();

        let cleaned = clean(source);
        let renamed = rename_ignores(&cleaned);
        let mut lines = renamed.lines().peekable();

        while let Some(line) = lines.next() {
            if let Some(value) = line.strip_prefix("TITLE ") {
                new_raffle.title = value.to_string()
            } else if let Some(value) = line.strip_prefix("WINMSG ") {
                new_raffle.message = value.to_string();
            } else if let Some(value) = line.strip_prefix("CAT ") {
                let category = Entry::try_from(value)?;
                let mut entries = Vec::new();

                while let Some(value) = is_next_indented(lines.peek().unwrap_or(&"")) {
                    entries.push(Entry::try_from(value)?);
                    lines.next();
                }
                new_raffle.content.push(Category::new(
                    category.name.to_string(),
                    category.weight,
                    entries,
                )?);
            }
        }
        Ok(new_raffle)
    }

    pub fn draw(&self, winners_number: usize) -> Result<Vec<String>, RaffleError> {
        let mut winners = Vec::new();
        for _ in 0..winners_number {
            let category_name = self.pick_category();
            let picked = match self.get(&category_name) {
                Some(c) => c.draw()?,
                None => return Err(RaffleError::UnexistingCategoryError(category_name)),
            };
            winners.push(picked);
        }
        Ok(winners)
    }

    fn pick_category(&self) -> String {
        match &self.scope {
            Scope::Global => {
                let (names, weights): (Vec<String>, Vec<f32>) = self
                    .content
                    .iter()
                    .map(|cat| (cat.name.clone(), cat.weight))
                    .unzip();
                draw_from(names, weights)
            }
            Scope::Just(c) => c.to_string(),
            Scope::Many(items) => {
                let (names, weights): (Vec<String>, Vec<f32>) = self
                    .content
                    .iter()
                    .filter(|&c| items.contains(&c.name))
                    .map(|cat| (cat.name.clone(), cat.weight))
                    .unzip();
                draw_from(names, weights)
            }
        }
    }

    fn get(&self, category_name: &str) -> Option<&Category> {
        self.content
            .iter()
            .find(|&cat| is_str_equal!(cat.name ; category_name))
    }

    fn get_mut(&mut self, category_name: &str) -> Option<&mut Category> {
        let Some(id) = self
            .content
            .iter()
            .position(|cat| is_str_equal!(cat.name ; category_name))
        else {
            return None;
        };
        self.content.get_mut(id)
    }

    pub fn ignore(&mut self, category_name: &str, entry_name: &str) {
        if let Some(entry) = self
            .get_mut(category_name)
            .and_then(|cat| cat.get_mut(entry_name))
        {
            entry.weight = 0.0;
        }
    }

    pub fn set_message(&mut self, message: &str) {
        self.message = message.to_string();
    }

    pub fn set_scope(&mut self, scope: Scope) {
        self.scope = scope;
    }

    pub fn count_entries(&self) -> usize {
        self.content.iter().map(|cat| cat.count_entries()).sum()
    }

    pub fn list_categories(&self) -> Vec<String> {
        self.content.iter().map(|cat| cat.name.clone()).collect()
    }

    pub fn insert_in(&mut self, category_name: &str, entry: Entry) {
        let Some(category) = self.get_mut(category_name) else {
            return;
        };
        category.add_entry(entry);
    }

    pub fn render_message_with(&self, name: &str) -> String {
        self.message.replace("{WINNER}", name)
    }

    pub fn take_entries(&mut self, other_raffle: &mut Raffle) {
        self.content.append(&mut other_raffle.content);
    }

    pub fn render_all_categories(&self) -> String {
        self.content.iter().map(|cat| cat.to_string()).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Category {
    name: String,
    weight: f32,
    entries: Vec<Entry>,
}
impl Category {
    fn new(name: String, weight: f32, entries: Vec<Entry>) -> Result<Category, RaffleError> {
        if entries
            .iter()
            .filter(|&entry| entry.weight.is_normal())
            .collect::<Vec<&Entry>>()
            .len()
            < 1
        {
            return Err(RaffleError::AllEntriesIgnored);
        }

        Ok(Category {
            name,
            weight,
            entries,
        })
    }

    fn count_entries(&self) -> usize {
        self.entries.len()
    }

    fn draw(&self) -> Result<String, RaffleError> {
        let (names, weights): (Vec<String>, Vec<f32>) = self
            .entries
            .iter()
            .map(|cat| (cat.name.to_string(), cat.weight))
            .unzip();
        if names
            .iter()
            .filter(|&name| !name.is_empty())
            .collect::<Vec<&String>>()
            .len()
            < 1
        {
            return Err(RaffleError::EmptyEntryList);
        }
        if weights
            .iter()
            .filter(|&w| w.is_normal())
            .collect::<Vec<&f32>>()
            .len()
            < 1
        {
            return Err(RaffleError::EmptyEntryList);
        }
        Ok(draw_from(names, weights))
    }

    fn get_mut(&mut self, name: &str) -> Option<&mut Entry> {
        let Some(id) = self
            .entries
            .iter()
            .position(|entry| is_str_equal!(entry.name ; name))
        else {
            return None;
        };
        self.entries.get_mut(id)
    }

    fn add_entry(&mut self, entry: Entry) {
        self.entries.push(entry);
    }
}
impl Display for Category {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "CAT {} #w:{}\n", self.name, self.weight)?;
        for entry in &self.entries {
            write!(f, " - {}\n", entry.to_string())?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    name: String,
    weight: f32,
}
impl Entry {
    fn new(name: &str, weight: f32) -> Entry {
        Entry {
            name: name.to_string(),
            weight,
        }
    }
}

impl Display for Entry {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} #weight:{}", self.name, self.weight)
    }
}

impl<'a> TryFrom<&'a str> for Entry {
    type Error = ParseWeightError;

    fn try_from(value: &'a str) -> Result<Entry, Self::Error> {
        let (name, raw_weight) = match value.replace("#weight:", "#w:").find("#w:") {
            Some(s) => (value[..s].trim(), value[s..].trim()),
            None => (value.trim(), "#w:1"),
        };
        let raw_weight = raw_weight.split(",").nth(0).unwrap();
        let weight = parse_weight(raw_weight)?;

        Ok(Entry::new(name, weight))
    }
}

fn draw_from(names: Vec<String>, weights: Vec<f32>) -> String {
    let index = WeightedIndex::new(weights)
        .unwrap()
        .sample(&mut rand::rng());
    names
        .get(index)
        .expect("unexpected error of bad indexing")
        .to_owned()
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum ParseWeightError {
    #[error("The weight `{0}` is invalid as such!")]
    InvalidWeight(String),

    #[error("The weight `{0}` has an invalid float number!")]
    Invalid(String),

    #[error("The weight `{0}` has an empty float number!")]
    Empty(String),

    #[error("The weight `{0}` has an unknown error.")]
    Unknown(String, FloatErrorKind),
}

impl ParseWeightError {
    fn from_error(err: ParseFloatError, source: &str) -> Self {
        match err.kind() {
            FloatErrorKind::Empty => ParseWeightError::Empty(source.to_owned()),
            FloatErrorKind::Invalid => ParseWeightError::Invalid(source.to_owned()),
            e => ParseWeightError::Unknown(source.to_owned(), e.clone()),
        }
    }
}

fn parse_weight(raw: &str) -> Result<f32, ParseWeightError> {
    let Some((_, raw_value)) = raw.split_once(":") else {
        return Err(ParseWeightError::InvalidWeight(raw.to_owned()));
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
