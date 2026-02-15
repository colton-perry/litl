use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    let contents = fs::read_to_string(&args[1]).expect("Could not open the file!");

    let tokens = lexer(&contents);
}

fn lexer(_text: & String){

}