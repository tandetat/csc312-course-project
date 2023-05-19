use std::collections::HashMap;

use crate::lang::*;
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
            println!("another iteration of the outermost loop");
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
            while self.peek() == "=" {
                println!("I am inside match!");
                self.advance();
                let lhs = vec.last().unwrap().clone();
                let pat: Box<Pattern>;
                let rexp: Box<Exp> = self.expression();
                let mut rhs: Box<Exp> = rexp.to_owned();
                match *lhs {
                    Statement::Let(_, _, _) => todo!(),
                    Statement::Exp(e) => {
                        match *e {
                            Exp::Num(n) => {
                                pat = pat_val(Value::Num(n));
                            },
                            Exp::Bool(b) => {
                                pat = pat_val(Value::Bool(b));
                            },
                            Exp::Plus(_, _) |
                            Exp::Subtr(_, _) |
                            Exp::Mult(_, _) |
                            Exp::And(_, _) |
                            Exp::Or(_, _) |
                            Exp::Neg(_) |
                            Exp::Ife(_, _, _) |
                            Exp::Eq(_, _) |
                            Exp::Neq(_, _) => panic!("Error parsing: only values, variables, and match expressions are patterns"),
                            Exp::Var(x) =>  {
                                pat = pat_var(x);
                            },   
                            Exp::Nil =>  {
                                    pat = pat_val(Value::Nil);
                            },   
                            Exp::Mat(p, e) => {
                                let mut vec_p: Vec<Box<Pattern>> = Vec::new();
                                pat = p;
                                let mut exp = e;
                                while let Exp::Mat(_p, _exp) = *exp.to_owned(){
                                    vec_p.push(_p.to_owned());
                                    exp = _exp;
                                }
                                let inner_p = exp_to_pat(exp.to_owned());
                                let mut output= mat(inner_p, rexp);
                                while !vec_p.is_empty(){
                                    output = mat(vec_p.pop().unwrap().clone(), output);
                                }
                                rhs = output;
                            },
                            Exp::Records(_) => todo!(),
                            Exp::List(_) => pat = exp_to_pat(e.to_owned()),
                        }
                    },
    
                }
                self.advance();
                vec.push(stmt_exp(mat(pat, rhs)));
            }
            if self.empty() {
                break;
            }
            while self.peek().as_str() != "let" && self.peek() != ";" && !self.empty() &&  self.peek() != "="{
               vec.push(stmt_exp(self.expression()));
               if self.empty() {
                println!("Returning from expression, empty");
                break;
            } else {
                println!("Returning from expression, token : {}", self.peek());
            }
            }
            if self.empty() {
                break;
            }
            while self.peek().as_str() == "let" && !self.empty() {
                println!("Inside let!");
                self.advance();
                let var_regex: Regex = Regex::new(r"\w+").unwrap();
                let type_regex: Regex = Regex::new(r"\w+").unwrap();
                let key = self.peek();
                let mut t: String;
                if key.to_owned() == "[" {
                    let vars:Vec<String> = self.parse_l_vars();
                    self.chomp(":");
                   let types = self.parse_l_types();
                    self.chomp("=");
                    let e = self.expression();
                    vec.push(stmt_let(vars, *type_lst(types), e));

                }
                else if var_regex.is_match(key.as_str()) {
                    self.advance();
                    self.chomp(":");
                    t = self.peek();
                    if type_regex.is_match(t.as_str()) {
                        let typ = type_from_str(t);
                        self.advance();
                        self.chomp("=");
                        let e = self.expression();
                        let mut vars:Vec<String> = Vec::from([key]);
                        vec.push(stmt_let(vars, *typ, e));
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

    fn parse_l_vars(&mut self) -> Vec<String> {
        let mut vars:Vec<String> = Vec::new();
        let var_regex: Regex = Regex::new(r"\w+").unwrap();
        if self.peek() == "[" {
            self.advance();
            if self.peek() == "]" {
                return vars;
            }
            while self.peek() != "]" && !self.empty(){
                if self.peek() == "[" {
                   let mut v = self.parse_l_vars();
                   vars.append(&mut v);
                } else {
                    let lst_key = self.peek();
                if !var_regex.is_match(lst_key.as_str()) {
                    panic!("Error parsing: wrong type of value in the left side of let statement")
                }
                vars.push(lst_key);
                self.advance();
                }
                if self.peek() == "]" {
                    break;
                } 
                self.chomp(",");    
            }
            if !self.empty() {
                self.chomp("]");
            }
            vars
        }
        else {
            panic!("Error parsing: problem parsing list of variables at {}", self.peek());
        }
    }
    fn parse_l_types(&mut self) -> Vec<Box<Type>> {
        let mut types:Vec<Box<Type>> = Vec::new();
        let type_regex: Regex = Regex::new(r"\w+").unwrap();
        if self.peek() == "[" {
            self.advance();
            if self.peek() == "]" {
                return types;
            }
            while self.peek() != "]" && !self.empty(){
                if self.peek() == "[" {
                   let inner_ts = self.parse_l_types();
                   types.push(type_lst(inner_ts));
    
                }
                else {
                    let st = self.peek();
                    if !type_regex.is_match(st.as_str()) {
                        panic!("Error parsing list of types at {}", st);
                    }
                    let _t = type_from_str(st);
                    types.push(_t);
                    self.advance();
                }
                if self.peek() == "]" {
                    break;
                } 
                self.chomp(",");    
            }
            if !self.empty() {
                self.chomp("]");
            }
            types
        }
        else {
            panic!("Error parsing: problem parsing list of types at {}", self.peek());
        }
    }
    fn expression(&mut self) -> Box<Exp> {
        // self.ife()
        self.list()
    }

    fn list(&mut self) -> Box<Exp> {
        println!("In list expression parser");
        let mut exprs:Vec<Box<Exp>> = Vec::new();
        let current = self.peek();
        if current == "[" {
            println!("Inside a list");
            self.advance();
            if self.peek() == "]" {
                return exp_lst(exprs);
            }
            while self.peek() != "]" && !self.empty() {
                let element = self.expression();
                println!("List element {}", pretty_print_exp(*element.to_owned()));
                exprs.push(element);
                if self.empty() {
                    return exp_lst(exprs);
                }
                if self.peek() == "]" {
                    break;
                }
                self.chomp(",");
            }
            self.chomp("]");
             exp_lst(exprs)
        } else {
            self.ife()
        }
        
    }
    fn ife(&mut self) -> Box<Exp> {
        //  since if does not have left side
        let mut expr: Box<Exp> = bool(false);
        let mut current = self.peek();
        if current != "if" {
            expr = self.bool_ops();
        } else {
            while !self.empty() && (self.peek().as_str() == "if") {
                current = self.peek();
                self.advance(); // move from if
                let cond: Box<Exp> = self.bool_ops();
                self.advance(); // skip then
                let then: Box<Exp> = self.bool_ops();
                self.advance(); // skip else
                let el: Box<Exp> = self.bool_ops();
                expr = ife(cond, then, el);
                if self.empty() {
                    break;
                }
            }
        }
        if self.empty() {
            println!("Returning from ife, empty");
        } else {
            println!("Returning from ife, token : {}", self.peek());
        }

        expr
    }
    fn bool_ops(&mut self) -> Box<Exp> {
        let mut expr = self.equalities();
        let mut current: String;
        while !self.empty() && (self.peek().as_str() == "&&" || self.peek().as_str() == "||") {
            current = self.peek();
            let lhs: Box<Exp> = expr;
            self.advance();
            let rhs: Box<Exp> = self.equalities();
            match current.as_str() {
                "&&" => expr = and(lhs, rhs),
                "||" => expr = or(lhs, rhs),
                &_ => {
                    panic!("Error parsing ${current}")
                }
            }
            if self.empty() {
                break;
            }
        }
        if self.empty() {
            println!("Returning from bool_ops, empty");
        } else {
            println!("Returning from bool_ops, token : {}", self.peek());
        }
        expr
    }
    fn equalities(&mut self) -> Box<Exp> {
        let mut expr = self.basic_ops();
        let mut current = self.peek();
        while !self.empty() && (self.peek().as_str() == "==" || self.peek().as_str() == "!=") {
            current = self.peek();
            let lhs: Box<Exp> = expr;
            println!("Define lhs");
            self.advance();
            println!("Go into rhs");
            let rhs: Box<Exp> = self.basic_ops();
            println!(
                "Am i getting in here? {} ",
                pretty_print_exp(*rhs.to_owned())
            );
            match current.as_str() {
                "==" => expr = eq(lhs, rhs),
                "!=" => expr = neq(lhs, rhs),
                &_ => {
                    panic!("Error parsing ${}", self.peek())
                }
            }
            println!("reaching end of equalities loop");

            if self.empty() {
                break;
            }
        }
        if self.empty() {
            println!("Returning from equalities, empty");
        } else {
            println!("Returning from equalities, token : {}", self.peek());
        }
        expr
    }
    fn basic_ops(&mut self) -> Box<Exp> {
        // Contengency because ! does not have left side
        let mut expr: Box<Exp> = bool(false);
        if self.peek() != "!" {
            expr = self.primary();
        }
        while !self.empty()
            && (self.peek().as_str() == "+"
                || self.peek().as_str() == "-"
                || self.peek().as_str() == "!")
        {
            let rhs: Box<Exp>;
            let lhs: Box<Exp>;
            match self.peek().as_str() {
                "!" => {
                    self.advance();
                    rhs = self.primary();
                    expr = neg(rhs);
                }
                n @ "+" | n @ "-" => {
                    lhs = expr;
                    self.advance();
                    println!("Getting into primary from basic ops");
                    rhs = self.primary();

                    match n {
                        "+" => expr = plus(lhs, rhs),
                        // "*" => expr = mult(lhs, rhs),
                        "-" => expr = subtr(lhs, rhs),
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
        if self.empty() {
            println!("Returning from basic_ops, empty");
        } else {
            println!("Returning from basic_ops, token : {}", self.peek());
        }
        expr
    }
    fn primary(&mut self) -> Box<Exp> {
        println!("In primary!");
        let current: lexer::Token = self.peek();
        let regex_var: Regex = Regex::new(r"\w+").unwrap();
        let regex_num: Regex = Regex::new(r"\d+").unwrap();
        if regex_num.is_match(current.as_str()) {
            self.advance();
            println!("leaving primary");
            num(current.parse().unwrap())
        } else if current == "true" {
            self.advance();
            println!("leaving primary");
            bool(true)
        } else if current == "false" {
            self.advance();
            println!("leaving primary");
            bool(false)
        }
        // else if current == ";" {
        //     self.chomp(";");
        // }
        else if current == "(" {
            self.advance();
            let expr: Box<Exp> = self.expression();
            println!("Returning from expression");
            self.chomp(")");
            println!("leaving primary");
            expr
        } else if regex_var.is_match(current.as_str()) {
            self.advance();
            println!("leaving primary");
            var(current) 
        }
        else if current == "{" {
            println!("We are in a record!");
            let mut fields:HashMap<String, Box<Exp>> = HashMap::new();
            self.advance();
            while !self.empty() && self.peek().as_str() != "}" {
                if regex_var.is_match(self.peek().as_str()) {
                    let key = self.peek();
                    self.advance();
                    println!("key: {key}");
                    self.chomp(":");
                    if !self.empty() && self.peek().as_str() != "}" &&  self.peek().as_str() != ","{
                        let exp = self.expression();
                        self.chomp(",");
                        fields.insert(key, exp);
                    }
                    else {
                        panic!("Error parsing record: wrong number of arguments");
                    }
                }
                else {
                    panic!("Error parsing record: expected alphanumerical string, got {}", self.peek());
                }
            }
            self.chomp("}");
            println!("Leaving a record!");
            exp_rec(fields)
        }
        else {
            panic!("Error parsing {current} at pos {}", self.pos)
        }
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
        //     crate::Value::Num(n) => print!("{}", n),
        //     crate::Value::Bool(b)  => print!("{}", b),
        //     crate::Value::Nil => print!("null"),
        // }
    }
}
