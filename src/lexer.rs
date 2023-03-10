/**
 * I basically took the code from lab 5 and rewrote it in Rust
 */

pub type Token = String;
use regex::Regex;
pub struct Lexer {
    pub(crate) pos: usize,
    pub(crate) src: String,
}
/** Constructs a new `Lexer` from the given `src` string. */
impl Lexer {
    fn empty(&self) -> bool {
        self.pos >= self.src.len()
    }
    fn peek(&self) -> String {
        if (self.empty()) {
            panic!("Lexer error: unexpected end of input while lexing.Lexer error: unexpected end of input while lexing.")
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
        if leader == "(" {
            self.advance();
            String::from("(")
        } else if leader == ")" {
            self.advance();
            String::from(")")
        } else {
            // N.B., identifiers are non-parentheses chunks of text
            let mut chk = leader;
            self.advance();
            let mut cur: String = self.peek();
            let re: Regex = Regex::new(r"/\S/").unwrap();
            while !self.empty() && re.is_match(cur.as_str()) && cur != "(" && cur != ")" {
                chk += cur.as_str();
                self.advance();
                cur = self.peek();
            }
            chk.to_owned()
        }
    }
    fn whitespace(&mut self) {
        let re: Regex = Regex::new(r"/\S/").unwrap();
        while !self.empty() && re.is_match(self.peek().as_str()) {
            self.advance()
        }
    }
    pub fn tokenize(&mut self) -> Vec<Token> {
        const ret: Vec<Token> = Vec::new();
        self.whitespace();
        while (!self.empty()) {
            ret.push(self.lex());
            self.whitespace();
        }
        ret
    }
}
