use crate::lang::{self, Statement, Value, Env, Exp, pretty_print_pat, pretty_print_val, Pattern};
use crate::lexer::{self, Token};
use crate::runtime;
use regex::Regex;

pub struct Parser {
    pub(crate) pos: usize,
    pub(crate) src: Vec<Token>,
}
impl Parser {
    /**
     * Advances pos
     */
    fn advance(&mut self) {
        self.pos += 1;
    }
    fn empty(&self) -> bool {
        return self.pos > self.src.len();
    }
    /**
     * Returns the current token the state is analyzing
     */
    fn peek(&self) -> String {
        if self.pos == self.src.len() {
            return ";".to_string();
        } else if self.empty() {
            panic!(
                "Error: state reached end of token stream too soon, pos {}",
                self.pos
            )
        }
        println!("{}", self.src[self.pos]);
        self.src[self.pos].clone()
    }
    fn chomp(&mut self, target: &'static str) -> String {
        if self.peek() == target {
            self.advance();
            String::from(target)
        } else {
            panic!("Failed to parse: expected {target}, received {}", self.peek());
        }
    }

    pub fn parse(&mut self) -> Vec<Box<Statement>> {
        self.statement()
    }
    fn statement(&mut self) ->  Vec<Box<Statement>>  {
        let mut vec: Vec<Box<Statement>> = Vec::new();
        let current: lexer::Token = self.peek();

        while !self.empty() {
            while self.peek() == ";" {
                println!("Chomping ;, empty? : {}", self.empty());
                self.advance();
                if self.empty() {
                    break;
                }
            }
            if self.empty() {
                break;
            }
            while self.peek().as_str() != "let" && self.peek() != ";" && !self.empty() {
               vec.push(lang::stmt_exp(self.expression()));
               println!("Returning from expression, empty? : {}", self.empty());
               if self.empty() {
                break;
            }
            }
            if self.empty() {
                break;
            }
            while self.peek().as_str() == "let" && !self.empty() {
                self.advance();
                let var_regex: Regex = Regex::new(r"\w+").unwrap();
                let type_regex: Regex = Regex::new(r"\w+").unwrap();
                let key = self.peek();
                let t: String;
                if var_regex.is_match(key.as_str()) {
                    
                    self.advance();
                    self.chomp(":");
                    t = self.peek();
                    if type_regex.is_match(t.as_str()) {
                        self.advance();
                        self.chomp("=");
                        let e = self.expression();
                        vec.push(lang::stmt_let(key, t, e));
                    }
                    else {
                        panic!(
                            "Expected alphanumerical characters for type declaration, received {}",
                            self.peek()
                        );
                    }
    
                } else {
                    panic!(
                        "Expected alphanumerical characters for variable declaration, received {}",
                        self.peek()
                    );
                }
                if self.empty() {
                    break;
                }
                println!("Returning from let statement, empty? : {}", self.empty());
            } 
        }  
        vec
    }
    fn expression(&mut self) -> Box<lang::Exp> {
        self.ife()
    }
    fn primary(&mut self) -> Box<lang::Exp> {
        println!("In primary!");
        let current: lexer::Token = self.peek();
        let regex_var: Regex = Regex::new(r"\w+").unwrap();
        let regex_num: Regex = Regex::new(r"\d+").unwrap();
        if regex_num.is_match(current.as_str()) {
            self.advance();
            println!("leaving primary");
            lang::num(current.parse().unwrap())
        } else if current == "true" {
            self.advance();
            println!("leaving primary");
            lang::bool(true)
        } else if current == "false" {
            self.advance();
            println!("leaving primary");
            lang::bool(false)
        }
        // else if current == ";" {
        //     self.chomp(";");
        // }
        else if current == "(" {
            self.advance();
            let expr: Box<lang::Exp> = self.expression();
            println!("Returning from expression");
            self.chomp(")");
            println!("leaving primary");
            expr
        } else if regex_var.is_match(current.as_str()) {
            self.advance();
            println!("leaving primary");
            lang::var(current) 
        }
        else {
            panic!("Error parsing {current} at pos {}", self.pos)
        }
    }

    fn equalities(&mut self) -> Box<lang::Exp> {
        let mut expr = self.basic_ops();
        let mut current = self.peek();
        while !self.empty() && (self.peek().as_str() == "==" || self.peek().as_str() == "!=") {
            current = self.peek();
            let lhs: Box<lang::Exp> = expr;
            println!("Define lhs");
            self.advance();
            println!("Go into rhs");
            let rhs: Box<lang::Exp> = self.basic_ops();
            println!(
                "Am i getting in here? {} ",
                lang::pretty_print_exp(*rhs.to_owned())
            );
            match current.as_str() {
                "==" => expr = lang::eq(lhs, rhs),
                "!=" => expr = lang::neq(lhs, rhs),
                &_ => {
                    panic!("Error parsing ${}", self.peek())
                }
            }
            println!("reaching end of equalities loop");

            if self.empty() {
                break;
            }
        }
        println!("before returning from equalities, pos: {}", self.pos);
        expr
    }
    fn basic_ops(&mut self) -> Box<lang::Exp> {
        // Contengency because ! does not have left side
        let mut expr: Box<lang::Exp> = lang::bool(false);
        if self.peek() != "!" {
            expr = self.primary();
        }
        while !self.empty()
            && (self.peek().as_str() == "+"
                || self.peek().as_str() == "-"
                || self.peek().as_str() == "!")
        {
            let rhs: Box<lang::Exp>;
            let lhs: Box<lang::Exp>;
            match self.peek().as_str() {
                "!" => {
                    self.advance();
                    rhs = self.primary();
                    expr = lang::neg(rhs);
                }
                n @ "+" | n @ "-" => {
                    lhs = expr;
                    self.advance();
                    println!("Getting into primary from basic ops");
                    rhs = self.primary();

                    match n {
                        "+" => expr = lang::plus(lhs, rhs),
                        // "*" => expr = lang::mult(lhs, rhs),
                        "-" => expr = lang::subtr(lhs, rhs),
                        &_ => {
                            let tok = self.peek();
                            panic!("Error parsing ${tok}")
                        }
                    }
                }
                &_ => {
                    let tok = self.peek();
                    panic!("Error parsing ${tok}")
                }
            }
            if self.empty() {
                break;
            }
        }
        expr
    }
    fn bool_ops(&mut self) -> Box<lang::Exp> {
        let mut expr = self.equalities();
        println!("Returning from equalities, empty? : {}", self.empty());
        let mut current: String;
        while !self.empty() && (self.peek().as_str() == "&&" || self.peek().as_str() == "||") {
            current = self.peek();
            let lhs: Box<lang::Exp> = expr;
            self.advance();
            let rhs: Box<lang::Exp> = self.equalities();
            match current.as_str() {
                "&&" => expr = lang::and(lhs, rhs),
                "||" => expr = lang::or(lhs, rhs),
                &_ => {
                    panic!("Error parsing ${current}")
                }
            }
            if self.empty() {
                break;
            }
        }
        expr
    }

    fn ife(&mut self) -> Box<lang::Exp> {
        //  since if does not have left side
        let mut expr: Box<lang::Exp> = lang::bool(false);
        let mut current = self.peek();
        if current != "if" {
            expr = self.bool_ops();
            println!("Returning from bool ops, empty? : {}", self.empty());
        } else {
            while !self.empty() && (self.peek().as_str() == "if") {
                current = self.peek();
                self.advance(); // move from if
                let cond: Box<lang::Exp> = self.bool_ops();
                self.advance(); // skip then
                let then: Box<lang::Exp> = self.bool_ops();
                self.advance(); // skip else
                let el: Box<lang::Exp> = self.bool_ops();
                expr = lang::ife(cond, then, el);
                if self.empty() {
                    break;
                }
            }
        }
        println!("Returning from ife, empty? : {}", self.empty());
        expr
    }
}

mod testing {
    use crate::{lexer, runtime};

    use super::Parser;

    #[test]
    fn test1() {
        // let mut lex: lexer::Lexer = lexer::Lexer {pos:0, src: String::from("1")};
        // let mut parser: Parser = Parser {pos: 0, src: lex.tokenize()};
        // let result = parser.parse();
        // let v = runtime::evaluate(result);
        // match v {
        //     crate::lang::Value::Num(n) => print!("{}", n),
        //     crate::lang::Value::Bool(b)  => print!("{}", b),
        //     crate::lang::Value::Nil => print!("null"),
        // }
    }
}
