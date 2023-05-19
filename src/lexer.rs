/**
 * I basically took the code from lab 5 and rewrote it in Rust
 */

pub type Token = String;
use regex::Regex;
pub struct Lexer {
    pub(crate) pos: usize,
    pub(crate) src: String,
    // guards: [String; 4],
}
/** Constructs a new `Lexer` from the given `src` string. */
impl Lexer {
    pub fn empty(&self) -> bool {
        self.pos >= self.src.len()
    }
    fn peek(&self) -> String {
        if self.empty() {
            panic!("Lexer error: unexpected end of input while lexing at pos {} of source {}", self.pos, self.src);
        } else {
            // This was the only way I found to do something like src[pos]
            // Very convoluted by the way, Rust does not deal well with Strings
            self.src.chars().nth(self.pos).unwrap().to_string()
        }
    }
    fn advance(&mut self) {
        self.pos += 1
    }

    fn lex(&mut self) -> Token {
        let leader: String = self.peek();
        // if leader == "("  || leader == ")" || self.peek() == ";" ||  self.peek() == ":"{
        //     self.advance();
        //     leader
        // } 
        if guard(leader.to_owned()) {
            self.advance();
            leader
        }
        else {
            // N.B., identifiers are non-parentheses chunks of text
            let mut chk = leader;
            self.advance();
            let re: Regex = Regex::new(r"\S").unwrap();
            // let num: Regex = Regex::new(r"/\d/").unwrap();
            // && num.is_match(cur.as_str())
            while !self.empty() && re.is_match(self.peek().as_str()) && !guard(self.peek()){
                chk += self.peek().as_str();
                self.advance();
            }
            chk.to_owned()
        }
    }
    pub fn whitespace(&mut self) {
        let re: Regex = Regex::new(r"\s").unwrap();
        while !self.empty() && re.is_match(self.peek().as_str()) {
            self.advance()
        }
    }
    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut ret: Vec<Token> = Vec::new();
        self.whitespace();
        while !self.empty() {
            ret.push(self.lex());
            self.whitespace();
        }
        ret
    }
}
fn guard(s: String) -> bool {
    match s.as_str() {
        "+" | "-" | "!" | "(" | ")" | ":" | ";" | "{" | "}" | "[" | "]" | "," => true,
        &_ => false,
    }
}
mod testing {
    use crate::{runtime};

    use super::Lexer;

  #[test]
    fn test1 (){
        let mut lex: Lexer = Lexer {pos:0, src: String::from("1")};
        print!("{}", lex.peek());
        // let v = runtime::evaluate(result);
        // match v {
        //     crate::lang::Value::Num(n) => print!("{}", n),
        //     crate::lang::Value::Bool(b)  => print!("{}", b),
        //     crate::lang::Value::Nil => print!("null"),
        // }
    }

}