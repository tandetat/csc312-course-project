use crate::lang;
use crate::lexer;
use regex::Regex;

pub struct Parser {
    pos: usize,
    src: Vec<lexer::Token>,
}
impl Parser {
    /**
     * Advances pos
     */
    fn advance(&mut self) {
        self.pos += 1;
    }
    fn empty(&self) -> bool {
        return self.pos >= self.src.len();
    }
    /**
     * Returns the current token the state is analyzing
     */
    fn peek(&self) -> String {
        if self.empty() {
            panic!("Error: state reached end of token stream too soon")
        }
        self.src[self.pos].clone()
    }
    fn chomp(&mut self, target: &'static str) -> String {
        if self.peek() == target {
            self.advance();
            String::from(target)
        } else {
            panic!("Failed to parse");
        }
    }

    fn parse(&mut self) -> Box<lang::Exp> {
        self.expression()
    }
    fn expression(&mut self) -> Box<lang::Exp> {
        self.ife()
    }
    fn primary(&mut self) -> Box<lang::Exp> {
        let current: lexer::Token = self.peek();
        let reg: Regex = Regex::new(r"/\d+/").unwrap();
        if reg.is_match(current.as_str()) {
            self.advance();
            lang::num(current.parse().unwrap())
        } else if current == "true" {
            self.advance();
            lang::bool(true)
        } else if current == "false" {
            self.advance();
            lang::bool(false)
        } else if current == "(" {
            self.advance();
            let expr: Box<lang::Exp> = self.expression();
            self.chomp(")");
            expr
        } else {
            panic!("Error parsing ${current}")
        }
    }

    fn equalities(&mut self) -> Box<lang::Exp> {
        let mut expr = self.basic_ops();

        let mut current: String = self.peek();
        while let "==" | "!=" = current.as_str() {
            if !self.empty() {
                let lhs: Box<lang::Exp> = expr;
                self.advance();
                let rhs: Box<lang::Exp> = self.basic_ops();
                match current.as_str() {
                    "==" => expr = lang::eq(lhs, rhs),
                    "!=" => expr = lang::neq(lhs, rhs),
                    &_ => {
                        panic!("Error parsing ${current}")
                    }
                }
                current = self.peek();
            } else {
                break;
            };
        }
        expr
    }
    fn basic_ops(&mut self) -> Box<lang::Exp> {
        // Contengency because ! does not have left side
        let mut expr: Box<lang::Exp> = lang::bool(false);
        if self.peek() != "!" {
            expr = self.primary();
        }
        while let "+" | "-" | "!" = self.peek().as_str() {
            if !self.empty() {
                let rhs: Box<lang::Exp>;
                let lhs: Box<lang::Exp>;
                match self.peek().as_str() {
                    "!" => {
                        self.advance();
                        rhs = self.primary();
                        expr = lang::neg(rhs);
                        break;
                    }
                    n @ "+" | n @ "-" => {
                        lhs = expr;
                        self.advance();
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
                        break;
                    }
                    &_ => {
                        let tok = self.peek();
                        panic!("Error parsing ${tok}")
                    }
                }
            } else {
                break;
            }
        }
        return expr;
    }
    fn bool_ops(&mut self) -> Box<lang::Exp> {
        let mut expr = self.equalities();

        let mut current = self.peek();
        while let "&&" | "||" = current.as_str() {
            if !self.empty() {
                let lhs: Box<lang::Exp> = expr;
                self.advance();
                let rhs: Box<lang::Exp> = self.equalities();
                let func;
                match current.as_str() {
                    "&&" => {
                        func = lang::and as fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>
                    }
                    "||" => func = lang::or as fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>,
                    &_ => {
                        panic!("Error parsing ${current}")
                    }
                }
                expr = func(lhs, rhs);
                current = self.peek();
            } else {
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
        } else {
            while let "if" = current.as_str() {
                if !self.empty() {
                    self.advance(); // move from if
                    let cond: Box<lang::Exp> = self.bool_ops();
                    self.advance(); // skip then
                    let then: Box<lang::Exp> = self.bool_ops();
                    self.advance(); // skip
                    let el: Box<lang::Exp> = self.bool_ops();
                    expr = lang::ife(cond, then, el);
                } else {
                    break;
                }
            }
        }
        expr
    }
    //   fn tert(&mut self)-> Box<lang::Exp>{
    //   let mut expr: Box<lang::Exp> = self.bool_ops();
    //   let mut current = self.peek();
    //     while let "?" = current.as_str(){
    //       self.advance();// move from if
    //       let then: Box<lang::Exp> = self.bool_ops();
    //       self.chomp(":") ;// skip then
    //       self.advance(); // skip
    //       let el: Box<lang::Exp>= self.bool_ops();
    //       expr = lang::tertiary(cond, then, el);
    //     }
    //   }
}

mod testing {
    use crate::lexer;

    use super::Parser;

  #[test]
    fn test1 (){
        let mut lex: lexer::Lexer = lexer::Lexer {pos:0, src: String::from("1 + 2")};
        let mut parser: Parser = Parser {pos: 0, src: lex.tokenize()};
        let result = parser.parse();
    }

}


