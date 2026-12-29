#![feature(extended_float_error_kind)]

use std::io::{self, Write};

use crate::parser::{Entry, Raffle, Scope};

pub mod parser;

const HELP_MSG: &str =
    "!draw <N>    - draw N winners with the given entries, or just one if N isnt speficied. 
!load <FILE>  - load from a file extern entries.
!quit !exit   - quit the program.
!entries      - shows the loaded entries and categories
!message      - set the message that will be printed when use \"!draw\"
!scope '<CATEGORY>', '<CATEGORY>', ...
              - set the scope to one or more categories
";

pub fn run_repl(preloaded_file: Option<String>) -> Result<(), io::Error> {
    let source = if preloaded_file.is_some() {
        preloaded_file.as_ref().unwrap()
    } else {
        ""
    };
    let mut raffle = match Raffle::from_str(&source) {
        Ok(r) => r,
        Err(e) => panic!("Error on parsing file: {e}"),
    };
    let categories = raffle.list_categories();
    let main = String::from("main");
    let default_category = categories.iter().nth(0).unwrap_or(&main);

    println!("<< Interactive Mode ; type !help for some advices >>\n");

    if preloaded_file.is_some() {
        println!(
            "[loaded {} lines, across: {}]",
            raffle.count_entries(),
            raffle.list_categories().join(", ")
        );
    }
    loop {
        let raw_entry = get_input(">>> ")?;
        let raw_entry = raw_entry.trim();

        if raw_entry.starts_with("!load") {
            let new_content = match std::fs::read_to_string(&raw_entry[6..]) {
                Ok(c) => Raffle::from_str(&c),
                Err(e) => {
                    eprintln!("ERROR: {e}\n");
                    continue;
                }
            };
            let mut new_content = match new_content {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("ERROR: {e}\n");
                    continue;
                }
            };
            raffle.take_entries(&mut new_content);
        } else if raw_entry == "!help" {
            println!("{HELP_MSG}");
        } else if raw_entry == "!entries" {
            println!("{}", raffle.render_all_categories());
        } else if raw_entry.starts_with("!scope") {
            if raw_entry == "!scope global" || raw_entry == "!scope all" {
                raffle.set_scope(Scope::Global);
                continue;
            }
            let groups: Vec<String> = raw_entry
                .strip_prefix("!scope ")
                .unwrap()
                .trim_matches('"')
                .split("\", \"")
                .map(|c| c.to_string())
                .collect();
            raffle.set_scope(Scope::from(groups));
        } else if raw_entry.starts_with("!draw") {
            let winners_number: usize = match check_after_prefix(raw_entry, "!draw") {
                Some(v) => match v.parse() {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("Error: Bad number! `1` set instead. \n\t{e}");
                        1
                    }
                },
                None => 1,
            };
            let winners = match raffle.draw(winners_number) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Error: {e}");
                    continue;
                }
            };
            for w in winners {
                println!("{}", raffle.render_message_with(&w));
            }
        } else if raw_entry.starts_with("!message") {
            let Some(msg) = check_after_prefix(raw_entry, "!message") else {
                eprintln!("Error: Could not read the message.");
                continue;
            };
            raffle.set_message(msg);
        } else if raw_entry == "!exit" || raw_entry == "!quit" {
            return Ok(());
        } else {
            let new_entry = match Entry::try_from(raw_entry) {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("Error on parsing the entry:\n\t{e}");
                    continue;
                }
            };
            raffle.insert_in(default_category, new_entry);
        }
    }
}

pub fn check_after_prefix<'a>(target: &'a str, prefix: &str) -> Option<&'a str> {
    let target_without_prefix = target.trim_prefix(prefix).trim();
    if target_without_prefix.len() >= 1 {
        Some(target_without_prefix)
    } else {
        None
    }
}

pub fn print_result(res: &str) {
    println!("The chosen was:\n\t{}\n", res)
}

fn get_input(msg: &str) -> io::Result<String> {
    print!("{msg}");
    io::stdout().flush()?;

    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer)?;

    Ok(buffer)
}
