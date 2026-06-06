use std::{env::args, fs, str::FromStr};

use picker::picker::Picker;

fn main() {
    let arg = get_arg().unwrap_or_else(|| "--repl".to_string());

    if &arg == "-r" || &arg == "--repl" {
        picker::run_repl().unwrap_or_else(|e| eprintln!("{e}"));
    } else {
        let content = fs::read_to_string(arg).expect("error on reading the entry.");
        let picker = Picker::from_str(&content).expect("error somewhere");

        picker::print_result(picker.draw());
    }
}

fn get_arg() -> Option<String> {
    let mut args = args();
    args.next();

    args.next()
}
