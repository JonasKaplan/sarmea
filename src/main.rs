#![allow(dead_code)]

mod structure;
mod parser;
mod interpreter;

use parser::parse;
use interpreter::interpret;

use std::fs;

fn main() {
    let parsed = parse(fs::File::open("").unwrap()).unwrap();
    let results = interpret(parsed);
    if !results.is_ok() {
        println!("{:?}", results);
    }
}
