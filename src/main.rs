mod bf_interpreter;
mod tui;

use crate::bf_interpreter::BFInterpreter;
use std::env;
use std::fs;

fn main() {
    let default_file_path = String::from("code.b");  
    let default_sleep_time = String::from("0");

    let args: Vec<String> = env::args().collect();
    let file_path = &args.get(1).unwrap_or(&default_file_path);
    let sleep_time_string = &args.get(2).unwrap_or(&default_sleep_time).clone();
    let sleep_time: u64 = sleep_time_string.parse().unwrap();

    let mut term = ratatui::init();
    let code = fs::read_to_string(file_path)
        .expect("Couldn't read file")
        .into_bytes();
    let interpreter = BFInterpreter::new(&code, sleep_time);

    interpreter.run(&mut term);

    ratatui::restore();
}
