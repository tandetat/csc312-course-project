use crate::lang;
use crate::lexer;

pub fn evaluate(exp: Box<lang::Exp>) -> lang::Value{
    match *exp {
        lang::Exp::Num(n) => lang::Value::Num(n),
        lang::Exp::Bool(b) => lang::Value::Bool(b),
        lang::Exp::Plus(e1, e2) => {
            let lhs = evaluate(e1);
            let rhs = evaluate(e2);
            match (lhs, rhs) {
                (lang::Value::Num(a), lang::Value::Num(b)) => lang::Value::Num(a + b),
                (_, lang::Value::Bool(_)) | (lang::Value::Bool(_), _) => panic!("Error eValueuating")
            }
        } 
        lang::Exp::Subtr(e1, e2) => {
            let lhs = evaluate(e1);
            let rhs = evaluate(e2);
            match (lhs, rhs) {
                (lang::Value::Num(a), lang::Value::Num(b)) => lang::Value::Num(a - b),
                (_, lang::Value::Bool(_)) | (lang::Value::Bool(_), _) => panic!("Error eValueuating")
            }
        } 
        ,
        lang::Exp::And(e1, e2) => {
            let lhs = evaluate(e1);
            let rhs = evaluate(e2);
            match (lhs, rhs) {
                (lang::Value::Bool(a), lang::Value::Bool(b)) => lang::Value::Bool(a && b),
                (_, lang::Value::Num(_)) | (lang::Value::Num(_), _) => panic!("Error eValueuating")
            }
        } 
        lang::Exp::Or(e1, e2) => {
            let lhs = evaluate(e1);
            let rhs = evaluate(e2);
            match (lhs, rhs) {
                (lang::Value::Bool(a), lang::Value::Bool(b)) => lang::Value::Bool(a || b),
                (_, lang::Value::Num(_)) | (lang::Value::Num(_), _) => panic!("Error eValueuating")
            }
        } 
        lang::Exp::Neg(e) => {
            let e = evaluate(e);
            match e {
                lang::Value::Num(_) => panic!("Error eValueuating"),
                lang::Value::Bool(b) => lang::Value::Bool(!b),
            }
        } 
        lang::Exp::Ife(_, _, _) => todo!(),
        lang::Exp::Eq(_, _) => todo!(),
        lang::Exp::Neq(_, _) => todo!(),
        // Subtr(Box<Exp>, Box<Exp>),
        // Mult(Box<Exp>, Box<Exp>),
        // And(Box<Exp>, Box<Exp>),
        // Or(Box<Exp>, Box<Exp>),
        // Neg(Box<Exp>),
        // // Tertiary(Box<Exp>, Box<Exp>, Box<Exp>),
        // Ife(Box<Exp>, Box<Exp>, Box<Exp>),
        // Eq(Box<Exp>, Box<Exp>),
        // Neq(Box<Exp>, Box<Exp>),
        // Value(Box<Exp>),
        // Nil,
        // Mat(Box<Pattern>, Box<Exp>),
    }
}