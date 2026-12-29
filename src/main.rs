use clap::Parser;
use std::{fs, io, str::FromStr};

use picker::{parser::Raffle, picker::Picker};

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
        let raffle = match Raffle::from_str(&text) {
            Ok(r) => r,
            Err(e) => panic!("Error on parsing file: {e}"),
        };
        let winners = raffle.draw(1).unwrap();
        for w in winners {
            println!("{}", raffle.render_message_with(&w));
        }
        // let picker = Picker::from_str(&text).expect("error somewhere");
        // let winner = picker.draw();
        // picker::print_result(winner);

        // if args.pop_winner {
        //     match fs::write(args.file.unwrap(), ignore(winner, &text)) {
        //         Ok(_) => (),
        //         Err(e) => {
        //             eprintln!("Some thing whent wrong on adding #ignore to winner.");
        //             eprintln!("ERROR: {e}")
        //         }
        //     };
        // }
    }
    Ok(())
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
