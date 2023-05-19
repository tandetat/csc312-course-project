use crate::lang::{self, Statement, Value, Env, Exp, pretty_print_pat, pretty_print_val, Pattern, val_rec, val_lst};
use crate::lang::pretty_print_exp;
use crate::lexer;

pub fn evaluate(exp: Box<Exp>, env: Env) -> Value{
    let s = pretty_print_exp(*exp.to_owned());
    match *exp {
        Exp::Num(n) => Value::Num(n),
        Exp::Bool(b) => Value::Bool(b),
        Exp::Plus(e1, e2) => {
            let lhs = evaluate(e1, env.to_owned());
            let rhs = evaluate(e2, env.to_owned());

            if let (Value::Num(a), Value::Num(b)) =  (lhs, rhs) {
                Value::Num(a + b)
            }
            else {
                panic!("Error evaluating {s}");
            }
            // match (lhs, rhs) {
            //     (Value::Num(a), Value::Num(b)) => Value::Num(a + b),
            //     (_, Value::Bool(_)) | (Value::Bool(_), _) 
            //     | (Value::Nil, _) | (_, Value::Nil)=> panic!("Error evaluating {s}"),
            // }
        } 
        Exp::Subtr(e1, e2) => {
            let lhs = evaluate(e1, env.to_owned());
            let rhs = evaluate(e2, env.to_owned());

            if let (Value::Num(a), Value::Num(b)) =  (lhs, rhs) {
                Value::Num(a - b)
            }
            else {
                panic!("Error evaluating {s}");
            }
            // match (lhs, rhs) {
            //     (Value::Num(a), Value::Num(b)) => Value::Num(a - b),
            //     (_, Value::Bool(_)) | (Value::Bool(_), _)
            //      | (Value::Nil, _) | (_, Value::Nil)=> panic!("Error evaluating {s}"),
            // }
        } 
        ,
        Exp::And(e1, e2) => {
            let lhs = evaluate(e1, env.to_owned());
            let rhs = evaluate(e2, env.to_owned());

            if let (Value::Bool(a), Value::Bool(b)) =  (lhs, rhs) {
                Value::Bool(a && b)
            }
            else {
                panic!("Error evaluating {s}");
            }
            // match (lhs, rhs) {
            //     (Value::Bool(a), Value::Bool(b)) => Value::Bool(a && b),
            //     (_, Value::Num(_)) | (Value::Num(_), _)   
            //     | (Value::Nil, _) | (_, Value::Nil)=> panic!("Error evaluating {s}"),
            // }
        } 
        Exp::Or(e1, e2) => {
            let lhs = evaluate(e1, env.to_owned());
            let rhs = evaluate(e2, env.to_owned());

            if let (Value::Bool(a), Value::Bool(b)) =  (lhs, rhs) {
                Value::Bool(a || b)
            }
            else {
                panic!("Error evaluating {s}");
            }
            // match (lhs, rhs) {
            //     (Value::Bool(a), Value::Bool(b)) => Value::Bool(a || b),
            //     (_, Value::Num(_)) | (Value::Num(_), _)   
            //     | (Value::Nil, _) | (_, Value::Nil)=> panic!("Error evaluating {s}"),
            // }
        } 
        Exp::Neg(e) => {
            let v = evaluate(e,env);
            if let Value::Bool(b) = v {
                Value::Bool(!b)
            }
            else {
                panic!("Error evaluating {s}");
            }
           
        } 
        Exp::Ife(cond, then, els) => {
            let c = evaluate(cond, env.to_owned());
            let t = evaluate(then, env.to_owned());
            let el = evaluate(els, env.to_owned());
            if let Value::Bool(b) = c {
                if let (Value::Num(_), Value::Num(_)) | (Value::Bool(_), Value::Bool(_)) | (Value::Rec(_), Value::Rec(_)) = (t.to_owned(), el.to_owned()) {
                    match b {
                        true =>  return t,
                        false => return el,
                    }
                } else {
                    panic!("Error evaluating {s}");
                }
               
            }else {
                panic!("Error evaluating {s}");
            }
        },
        Exp::Eq(e1, e2) => {
            let lhs = evaluate(e1, env.to_owned());
            let rhs = evaluate(e2, env.to_owned());

            if let  (Value::Num(a), Value::Num(b)) = (lhs.to_owned(), rhs.to_owned()) {
                return Value::Bool(a ==  b);
            }
            if let  (Value::Bool(a), Value::Bool(b)) = (lhs.to_owned(), rhs.to_owned()) {
                return Value::Bool(a ==  b);
            }
            else if let (Value::Nil, Value::Nil) = (lhs, rhs){
                return  Value::Bool(true);
            } else {
                panic!("Error evaluating {s}")
            }
        } ,
        Exp::Neq(e1, e2) => {
            let lhs = evaluate(e1, env.to_owned());
            let rhs = evaluate(e2, env.to_owned());
            if let  (Value::Num(a), Value::Num(b)) = (lhs.to_owned(), rhs.to_owned()) {
                return Value::Bool(a !=  b);
            }
            if let  (Value::Bool(a), Value::Bool(b)) = (lhs.to_owned(), rhs.to_owned()) {
                return Value::Bool(a !=  b);
            }
            else if let (Value::Nil, Value::Nil) = (lhs, rhs){
                return  Value::Bool(false);
            } else {
                panic!("Error evaluating {s}")
            }
        } ,
        Exp::Mult(e1, e2) => {
            let lhs = evaluate(e1, env.to_owned());
            let rhs = evaluate(e2, env.to_owned());
            if let (Value::Num(a), Value::Num(b)) =  (lhs, rhs) {
                Value::Num(a * b)
            }
            else {
                panic!("Error evaluating {s}");
            }
        } ,
        Exp::Nil => Value::Nil,
        Exp::Mat(p, e) => {
            let v = evaluate(e, env.to_owned());

            let (output, _) = pattern_match(p, Box::new(v), env);
            *output

        },
        Exp::Var(x) => {
            if env.has(x.to_owned()) {
                env.get(x)
        }
        else {
            panic!("Runtime error: unbound variable '${x}'");
        }
    }
        Exp::Records(fields) => *val_rec(fields.into_iter().map(|(s,e)| (s, Box::new(evaluate(e, env.to_owned())))).collect()),
        Exp::List(l) => *val_lst(l.into_iter().map(|exp|Box::new(evaluate(exp, env.to_owned()))).collect()),
}
}

pub fn pattern_match(p: Box<Pattern>, v: Box<Value>, env:Env ) -> (Box<Value>, Env){
    let sp = pretty_print_pat(*p.to_owned());
    let sv = pretty_print_val(*v.to_owned());
    match *p {
        Pattern::Lp(lp) => {
            if let Value::List(lv) = *v.to_owned() {
                if lp.len() != lv.len() {
                    panic!("Error pattern-matching: tried to match lists of different sizes")
                } else {
                    let mut _env = env.to_owned();
                    (val_lst(lp.into_iter().zip(lv.into_iter()).map(|(_p, _v) | -> Box<Value> {
                        let _output:Box<Value>;
                        (_output, _env) = pattern_match(_p, _v, _env.to_owned());
                        _output
                    }).collect()), _env)
                }
            } else {
                panic!("Error pattern-matching: tried to match a list with another data-type");
            }
        },
        Pattern::Var(x) =>  
        {
            let new_env = env.extend_unit(x, *v.to_owned());
            (v, new_env)
        },
       
        Pattern::Val(x) => 
        {
            match x {
                Value::Num(n) => {
                    if let  Value::Num(m)  = *v { 
                        if(n != m){
                            panic!("Error pattern matching${sp} and ${sv}")
                        }
                        else {
                            return (Box::new(Value::Num(n)), env)
                        }
                       }
                       else {
                        panic!("Error pattern matching ${sp} and ${sv}")
                       }
                }, 
                Value::Bool(b1) =>{
                    if let  Value::Bool(b2)  = *v {
                        if b1 != b2 {
                            panic!("Error pattern matching ${sp} and ${sv}")
                        }
                        else {
                           return (Box::new(Value::Bool(b1)), env);
                        }
                       }
                       else {
                        
                        panic!("Error pattern matching {sp} and ${sv}")
                       }
                },
                Value::Nil => (Box::new(Value::Nil), env),
                Value::Rec(_) => panic!("Error pattern-matching: a record is not an acceptable value-type pattern."),
                Value::List(_) => panic!("Error pattern-matching: a list is not a value-type pattern."),
            }
            }
           }
    
}
/*
match *v {
            lang::Value::Num(n) =>  match x {
                | lang::Value::Bool(_) | lang::Value::Nil => panic!("Error pattern matching"),
                    lang::Value::Num()

            }, */

// fn execute_helper(s:Statement, mut env: Env) -> Value {
//     if let Statement::Let(x, t, e) = s {
//         let v = evaluate(e, env.to_owned());
//         env.set(x, v.to_owned());
//         v
//     } else if let Statement::Exp(e)  =s {
//         evaluate(e, env.to_owned())
//     } else {

//     }

pub fn execute (s: Statement, env: Box<Env>) -> (Value, Box<Env>) {
    match s {
        Statement::Let(x, _, e) => {
            let mut _env: Env;
            let v = evaluate(e, *env.to_owned());
           if x.len() == 1 {
            _env = env.extend_unit(x[0].to_owned(), v.to_owned());
           }
           else{
            if let Value::List(lv) = v {
                if x.len() != lv.len() {
                    panic!("Runtime error: let statement has are more items in the expression than variables")
                } else {
                    _env = env.extend_list(x.to_owned(), lv.into_iter().map(|b| *b).collect::<Vec<Value>>().to_owned());
                }
                
            }
            else {
                panic!("Runtime error: more than one variable for a non-list expression ")
            }
           }
        (Value::Nil, Box::new(_env))
        },
        Statement::Exp(e) =>  (evaluate(e, *env.to_owned()), env), 
    }
    
}