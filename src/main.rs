use clap::Parser;
use std::{fs, io};

use picker::parser::{Raffle, Scope};

#[derive(Parser, Debug)]
#[command(version, about = "A simple program to draw an item from a given list")]
struct Args {
    /// A file that contains a list of entries
    file: Option<String>,

    /// Before raffling, opens the interactive mode
    #[arg(short = 'I', long = "interactive")]
    interactive: bool,

    /// With a file, it adds a `#ignore` in the winner entry
    #[arg(short = 'P', long = "pop-winner")]
    pop_winner: bool,

    /// With a file, lists all available categories
    #[arg(long = "list-categories")]
    list: bool,

    /// With a file, counts all available
    #[arg(long = "count-entries")]
    count: bool,

    /// With a file, it adds a `#ignore` in the winner entry
    #[arg(short = 'W', long = "winners-amount", default_value_t = 1)]
    winners_amount: usize,

    /// With a file, it adds a `#ignore` in the winner entry
    #[arg(short = 'S', long = "scope", value_delimiter = ',')]
    scope: Vec<String>,
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    let content = if let Some(file) = &args.file {
        Some(fs::read_to_string(file)?)
    } else {
        None
    };

    if args.interactive || content.is_none() {
        picker::run_repl(content).unwrap_or_else(|e| eprintln!("{e}"));
    } else if let Some(text) = content {
        let mut raffle = match Raffle::from_str(&text) {
            Ok(r) => r,
            Err(e) => panic!("Error on parsing file: {e}"),
        };

        if args.list {
            println!(
                "The categories are: {}",
                raffle.list_categories().join(", ")
            );
        } else if args.count {
            println!("It have {} entries.", raffle.count_entries());
        } else {
            let scope = build_scope(&args.scope);
            raffle.set_scope(scope);
            let winners: Vec<String> = match raffle.draw(args.winners_amount) {
                Ok(r) => r,
                Err(e) => panic!("Error on reading the file: \n\t{e}"),
            };
            for w in winners {
                println!("{}", raffle.render_message_with(&w));
                if args.pop_winner {
                    ignore_and_eprint(args.file.as_ref().unwrap(), &w, &text)
                }
            }
            // let picker = Picker::from_str(&text).expect("error somewhere");
            // let winner = picker.draw();
            // picker::print_result(winner);
        }
    }
    Ok(())
}

fn build_scope(scope: &[String]) -> Scope {
    let is_global = scope.iter().any(|scope| {
        let scope = scope.trim();
        scope.eq_ignore_ascii_case("all") || scope.eq_ignore_ascii_case("global")
    });

    if is_global {
        Scope::Global
    } else {
        Scope::from(scope.to_owned())
    }
}

fn ignore_and_eprint(path: &str, target: &str, text: &str) {
    let writing_result = fs::write(path, ignore(target, text));
    if let Err(e) = writing_result {
        eprintln!("Some thing whent wrong on adding #ignore to winner.");
        eprintln!("ERROR: {e}")
    };
}

fn ignore(target: &str, entries: &str) -> String {
    entries
        .lines()
        .map(|line| {
            if !line.contains(target) {
                return format!("{line}\n");
            }
            if let Some(idx) = line.find(" #w") {
                let (head, _) = line.split_at(idx);
                format!("{head} #ignore\n")
            } else {
                format!("{line} #ignore\n")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_arguments() {
        let args = Args::try_parse_from(&["bin.exe"]).unwrap();
        assert_eq!(args.file, None);
        assert!(!args.interactive);
        assert!(!args.pop_winner);
    }

    #[test]
    fn test_with_file_and_flags() {
        let args = Args::try_parse_from(&["bin.exe", "path/to/file", "-I", "-P"]).unwrap();
        assert_eq!(args.file, Some("path/to/file".to_string()));
        assert!(args.interactive);
        assert!(args.pop_winner);
    }

    #[test]
    fn test_interactive_long_flag() {
        let args = Args::try_parse_from(&["bin.exe", "--interactive"]).unwrap();
        assert!(args.interactive);
    }
    #[test]
    fn test_adding_ignore_tag() {
        let entries = "Ana\nAlex\nRob\n\nKanna\nLaura\nJohn\n";
        let result = ignore("Kanna", entries);
        assert_eq!(result, "Ana\nAlex\nRob\n\nKanna #ignore\nLaura\nJohn\n");

        let entries = "Ana\nAlex\nRob\n\nKanna #w 2\nLaura\nJohn\n";
        let result = ignore("Kanna", entries);
        assert_eq!(result, "Ana\nAlex\nRob\n\nKanna #ignore\nLaura\nJohn\n");

        let entries = "#weight 10\n - Yo\n - Kanna\n - Laura\n";
        let result = ignore("Kanna", entries);
        assert_eq!(result, "#weight 10\n - Yo\n - Kanna #ignore\n - Laura\n");
    }
}
