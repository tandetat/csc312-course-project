use std::collections::HashMap;
use std::io;
use std::io::prelude::*;

use lang::{pretty_print_stmt, Env, Value, pretty_print_val};

use crate::{runtime::*, lang::{Ctx, Type}, typechecker::typecheck_stmt};

mod lang;
mod lexer;
mod parser;
mod runtime;
mod typechecker;

fn main() {
    let mut buffer = String::new();
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    while let Some(line) = lines.next() {
        let last_input = line.unwrap();

        // stop reading
        if last_input.len() == 0 {
            break;
        }

        // add a new line once user_input starts storing user input
        if buffer.len() > 0 {
            buffer.push_str("\n");
        }

        // store user input
        buffer.push_str(&last_input);
    }
    let mut lex: lexer::Lexer = lexer::Lexer {pos:0, src: buffer };
    let tokens = lex.tokenize();
    println!("{}", tokens[tokens.len() - 1 ]);
    // tokens.iter().for_each(|t| println!("{}", t));
    let mut parser : parser::Parser = parser::Parser {pos: 0, src: tokens};
    let vec = parser.parse();

    let iter = vec.into_iter();
    iter.clone().for_each(|s| println!("{}", pretty_print_stmt(*s.to_owned())));
    let mut env = Box::new(Env {outer: None, bindings: HashMap::new()});
    let mut ctx = Box::new(Ctx {outer: None, bindings: HashMap::new()});
    iter.map( |s | {
        let v: Value;
        (ctx, _) = typecheck_stmt(ctx.to_owned(), *s.to_owned());
        (v, env) = execute(*s.to_owned(), env.to_owned()); 
        v
    }).for_each(|v| println!("{}", pretty_print_val(v.to_owned())));

}
#[test]
fn test_lang() {
    println!()
}
