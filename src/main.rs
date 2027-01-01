use std::collections::HashMap;
use std::fs;

mod error_stuf;
mod interpreter;
mod lexer;
mod nodes;
mod parser;
mod tokens;

use error_stuf::{AyError, ErrorType, render_error};
use interpreter::*;
use lexer::lexer;
use nodes::*;
use parser::*;
use tokens::TokenType;
// use std::env;

fn main() {
    // let args: Vec<String> = env::args().collect();
    // let program_name = args[1].clone();
    let content: Result<String, std::io::Error> = fs::read_to_string("file.ayl");

    let code = match content {
        Ok(code) => code,
        Err(err) => {
            println!("Error reading file: {}", err);
            return;
        }
    };

    if code.trim().is_empty() {
        return;
    }

    let lexed_code = match lexer(&code) {
        Ok(o) => o,
        Err(e) => {
            render_error(e);
            return;
        }
    };

    if lexed_code.is_empty() {
        return;
    }
    let current_token = Some(lexed_code[0].clone());

    let mut parser = Parser {
        tokens: lexed_code,
        index: 0,
        current_token: current_token,
    };
    let mut interpreter = Interpreter {
        var_list: HashMap::new(),
        func_register: HashMap::new(),
    };

    let parsed_code_vec = parser.parse();

    // println!("{:?}", parsed_code_vec);

    let code = match parsed_code_vec {
        Ok(o) => o,
        Err(e) => {
            render_error(e);
            return;
        }
    };

    for node in code {
        match interpreter.visit(node) {
            Ok(o) => o,
            Err(e) => {
                render_error(e);
                return;
            }
        };
    }
}
