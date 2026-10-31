use clap::Parser;
use std::{fs, io, str::FromStr};

use picker::picker::Picker;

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

    let content = if let Some(file) = args.file {
        Some(fs::read_to_string(file)?)
    } else {
        None
    };

    if args.interactive || content.is_none() {
        picker::run_repl(content).unwrap_or_else(|e| eprintln!("{e}"));
    } else if content.is_some() {
        let picker = Picker::from_str(&content.unwrap()).expect("error somewhere");
        picker::print_result(picker.draw());
    }

    Ok(())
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
}
