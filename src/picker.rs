use rand::distr::weighted::WeightedIndex;
use rand::prelude::*;

use std::num::ParseFloatError;
use std::str::FromStr;

const NULL_ENTRY: (String, f32) = (String::new(), 0.0);
const IGNORE_TAGS: [&str; 5] = ["#ignore", "#...", "#title", "#comment", "#label"];

pub struct Picker {
    values: Vec<String>,
    dist: WeightedIndex<f32>,
}

impl Picker {
    pub fn new(values: Vec<String>, weights: Vec<f32>) -> Self {
        let dist = WeightedIndex::new(weights).unwrap();
        Self { values, dist }
    }

    pub fn draw(&self) -> &str {
        let index = self.dist.sample(&mut rand::rng());
        self.values
            .get(index)
            .expect("unexpected error of bad indexing")
    }
}

impl FromStr for Picker {
    type Err = ParseFloatError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut current_weight: Option<f32> = None;

        let (values, weights): (Vec<String>, Vec<f32>) = s
            .lines()
            .filter(|line| !have_ignore_tags(line))
            .map(|line| {
                let (entry, weight_str) = get_entry(line);
                let weight = extract_weight(weight_str);

                if entry.trim().is_empty() && !weight_str.is_empty() {
                    current_weight = Some(weight);
                    return NULL_ENTRY;
                }

                if has_indentation(entry) {
                    let clean_entry = entry
                        .replacen("—", "", 1)
                        .replacen("-", "", 1)
                        .trim()
                        .to_string();
                    (clean_entry, current_weight.unwrap_or(weight))
                } else {
                    current_weight = None;
                    (entry.trim().to_string(), weight)
                }
            })
            .filter(|(value, weight)| !value.is_empty() || *weight > 0.0f32)
            .collect();

        Ok(Picker::new(values, weights))
    }
}

fn has_indentation(entry: &str) -> bool {
    let trimmed_entry = entry.trim();
    trimmed_entry.starts_with("-") || trimmed_entry.starts_with("—")
}

fn extract_weight(weight_str: &str) -> f32 {
    weight_str
        .to_lowercase()
        .replace("#w ", "#weight ")
        .strip_prefix("#weight ")
        .expect("#weight need to be followed by a float number.")
        .parse::<f32>()
        .unwrap_or(1.0)
}

fn get_entry(line: &str) -> (&str, &str) {
    let unaliased_line = line.to_lowercase().replace("#w ", "#weight ");

    if let Some(idx) = unaliased_line.find("#weight") {
        return line.split_at(idx);
    }
    (line, "#weight 1.0")
}

fn have_ignore_tags(line: &str) -> bool {
    IGNORE_TAGS
        .iter()
        .map(|tag| line.ends_with(*tag))
        .collect::<Vec<bool>>()
        .contains(&true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_extract_weight() {
        assert_eq!(extract_weight("#weight 1.0"), 1.0);
        assert_eq!(extract_weight("#WEIGHT 1.5"), 1.5);
        assert_eq!(extract_weight("#wEiGhT 2"), 2.0);
        assert_eq!(extract_weight("#w 2.5"), 2.5);
        assert_eq!(extract_weight("#W 3"), 3.0);
    }
}

#[cfg(test)]
mod from_str_tests {
    use super::*;

    fn parse(input: &str) -> (Vec<String>, Vec<f32>) {
        let picker: Picker = input.parse().expect("from_str nunca retorna Err");
        (picker.values, picker.dist.weights().collect())
    }

    #[test]
    fn always_returns_ok() {
        assert!("".parse::<Picker>().is_ok());
        assert!("hi".parse::<Picker>().is_ok());
        assert!("hello".parse::<Picker>().is_ok());
        assert!("a#weight 2".parse::<Picker>().is_ok());
        assert!("a #weight 2.0".parse::<Picker>().is_ok());
        assert!("\na#weight 2".parse::<Picker>().is_ok());
        assert!("#weight 2.0\n-a".parse::<Picker>().is_ok());
        assert!("#weight 2\n -a".parse::<Picker>().is_ok());
        assert!("#weight 2.0\n- a".parse::<Picker>().is_ok());
    }

    #[test]
    fn root_item_default_weight() {
        assert_eq!(
            parse("hello\nworld"),
            (vec!["hello".into(), "world".into()], vec![1.0, 1.0])
        );
    }

    #[test]
    fn root_item_default_weight_with_whitespace() {
        assert_eq!(
            parse("   hello   \n   world"),
            (vec!["hello".into(), "world".into()], vec![1.0, 1.0])
        );
    }

    #[test]
    fn root_item_explicit_weight() {
        assert_eq!(
            parse("hello #weight 2.5"),
            (vec!["hello".into()], vec![2.5])
        );
    }

    #[test]
    fn root_item_explicit_weight_crazy_case() {
        assert_eq!(parse("hello #WeIgHt 2"), (vec!["hello".into()], vec![2.0]));
    }

    #[test]
    fn root_item_explicit_alias_weight() {
        assert_eq!(parse("hello #w 3.0"), (vec!["hello".into()], vec![3.0]));
    }

    #[test]
    fn root_item_explicit_alias_weight_uppercase() {
        assert_eq!(parse("hello #W 3"), (vec!["hello".into()], vec![3.0]));
    }

    #[test]
    fn weight_with_trailing_space_before() {
        assert_eq!(
            parse("item #weight  5.0"), //
            (vec!["item".into()], vec![5.0])
        );
    }

    #[test]
    fn weight_with_trailing_space_after() {
        assert_eq!(
            parse("item #weight 5.0  "),
            (vec!["item".into()], vec![5.0])
        );
    }

    #[test]
    fn non_initial_block_mark_doenst_make_a_block() {
        assert_eq!(parse("abc - def"), (vec!["abc - def".into()], vec![1.0]));
    }

    #[test]
    fn weight_header_sets_current_for_block_items() {
        assert_eq!(
            parse("#weight 2.0\n - item1\n - item2"),
            (vec!["item1".into(), "item2".into()], vec![2.0, 2.0])
        );
    }

    #[test]
    fn crlf_line_endings_behave_like_lf() {
        assert_eq!(
            parse("#weight 2.0\r\n- a\r\n- b"),
            (vec!["a".into(), "b".into()], vec![2.0, 2.0])
        );
    }

    #[test]
    fn weight_header_alias() {
        assert_eq!(parse("#w 3.0\n- item"), (vec!["item".into()], vec![3.0]));
    }

    #[test]
    fn weight_header_with_leading_whitespace() {
        assert_eq!(
            parse("   #weight 4.5\n- item"),
            (vec!["item".into()], vec![4.5])
        );
    }

    #[test]
    fn second_header_updates_current_weight() {
        assert_eq!(
            parse("#weight 2.0\n - a\n#weight 3.0\n - b"),
            (vec!["a".into(), "b".into()], vec![2.0, 3.0])
        );
    }

    #[test]
    fn block_item_takes_own_weight_when() {
        assert_eq!(
            parse("#weight 2.0\n- item a #weight 5.0\n- item b"),
            (vec!["item a".into(), "item b".into()], vec![5.0, 2.0])
        );
    }

    #[test]
    fn block_item_with_leading_space_marker() {
        assert_eq!(
            parse("#weight 1\n  - nested"),
            (vec!["nested".into()], vec![1.0])
        );
    }

    #[test]
    fn block_indentation_with_many_whitespaces_doesnt_break() {
        assert_eq!(
            parse("#weight 1.5\n-   item #weight"),
            (vec!["item".into()], vec![1.5])
        );

        assert_eq!(
            parse("#weight 1\n-   item #weight 1.5"),
            (vec!["item".into()], vec![1.5])
        );
    }

    #[test]
    fn root_entry_resets_current_weight_to_default() {
        let input = "#weight 2.0\n- a\nroot\nb";
        assert_eq!(
            parse(input),
            (
                vec!["a".into(), "root".into(), "b".into()],
                vec![2.0, 1.0, 1.0],
            )
        );
    }

    #[test]
    fn root_entry_resets_and_uses_its_own_weight() {
        let input = "#weight 2.0\n- a\nroot #weight 9.0\n- b";
        assert_eq!(
            parse(input),
            (
                vec!["a".into(), "root".into(), "b".into()],
                vec![2.0, 9.0, 1.0],
            )
        );
    }

    #[test]
    fn header_after_root_entry_works() {
        let input = "x\n#weight 3.0\n- a";
        assert_eq!(parse(input), (vec!["x".into(), "a".into()], vec![1.0, 3.0]));
    }

    #[test]
    fn empty_line_only_line_doesnt_reset_weight() {
        assert_eq!(
            parse("#weight 2.0\n- a\n\n- b"),
            (vec!["a".into(), "b".into()], vec![2.0, 2.0])
        );
    }

    #[test]
    fn whitespace_only_line_doesnt_reset_weight() {
        assert_eq!(
            parse("#weight 2.0\n- a\n   \n- b"),
            (vec!["a".into(), "b".into()], vec![2.0, 2.0])
        );
    }

    #[test]
    fn parse_successifully_spaceless_ignore_tag() {
        let input = "keep #weight 1.0\ndrop#ignore";
        let (vals, _) = parse(input);
        assert_eq!(vals, vec!["keep".to_string()]);
    }
    #[test]
    fn root_entry_with_ignore_tag_is_skipped() {
        let input = "keep #weight 1.0\ndrop #ignore";
        let (vals, _) = parse(&input);
        assert_eq!(vals, vec!["keep".to_string()]);
    }

    #[test]
    fn block_entries_with_ignore_tag_is_skipped() {
        let input = "#weight 2.0\n- keep\n- drop#ignore";
        let (vals, _) = parse(&input);
        assert_eq!(vals, vec!["keep".to_string()]);
    }

    #[test]
    fn header_wins_over_ignore_tag() {
        let input = "#weight 2.0 #ignore\n- item";
        assert_eq!(parse(&input), (vec!["item".into()], vec![2.0]));
    }

    #[test]
    fn multiple_root_entries_each_with_own_weight() {
        let input = "a #weight 1.5\nb #weight 2.5\nc";
        assert_eq!(
            parse(input),
            (
                vec!["a".into(), "b".into(), "c".into()],
                vec![1.5, 2.5, 1.0],
            )
        );
    }

    #[test]
    fn realistic_example() {
        let input = "#weight 2.0
 - buy milk
 - buy bread
#weight 1.5
 - call mom
notes
todo
";
        assert_eq!(
            parse(input),
            (
                ["buy milk", "buy bread", "call mom", "notes", "todo"]
                    .into_iter()
                    .map(String::from)
                    .collect::<Vec<_>>(),
                vec![2.0, 2.0, 1.5, 1.0, 1.0],
            )
        );
    }

    #[test]
    fn empty_input() {
        assert_eq!(parse(""), (vec![], vec![]));
        assert_eq!(parse(" \n  "), (vec![], vec![]));
        assert_eq!(parse("\t\n\t\t"), (vec![], vec![]));
        assert_eq!(parse("\n\n"), (vec![], vec![]));
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn single_dash_panics_in_get_indentation() {
        let _ = "-\n".parse::<Picker>();
    }

    #[test]
    #[should_panic]
    fn root_entry_out_of_block_panics() {
        let _ = "- abc".parse::<Picker>();
        let _ = "— abc #weight 2.0".parse::<Picker>();
        let _ = "- item #weight 5.0".parse::<Picker>();

        let _ = "#weight 2.0\n- a\nroot\n- b".parse::<Picker>();
    }

    #[test]
    fn parse_failure_to_bad_weight() {
        assert!("hello #weight abc".parse::<Picker>().is_err());
    }
}
