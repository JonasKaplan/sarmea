#![allow(dead_code)]
#![allow(clippy::needless_return)]
#![allow(clippy::unused_unit)]

mod language_structures;
mod parser;
mod interpreter1;

use parser::parse;
use interpreter1::interpret;

use std::fs;

fn main() -> () {
    let parsed = parse(fs::File::open("").unwrap()).unwrap();
    let results = interpret(parsed);
    if results.is_err() {
        println!("{:?}", results);
    }
}
