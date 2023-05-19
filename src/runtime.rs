use crate::lang::{self, Statement, Value, Env, Exp, pretty_print_pat, pretty_print_val, Pattern, val_rec};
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
}
}

pub fn pattern_match(p: Box<Pattern>, v: Box<Value>, env:Env ) -> (Box<Value>, Env){
    let sp = pretty_print_pat(*p.to_owned());
    let sv = pretty_print_val(*v.to_owned());
    match *p {
        Pattern::Lp(_) => todo!(),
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
                Value::Rec(_) => todo!(),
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
        Statement::Let(x, t, e) => {
            let v = evaluate(e, *env.to_owned());
        let e = env.extend_unit(x, v.to_owned());
        (Value::Nil, Box::new(e))
        },
        Statement::Exp(e) =>  (evaluate(e, *env.to_owned()), env), 
    }
    
}