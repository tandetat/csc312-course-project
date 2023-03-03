mod lang;
mod lexer;
mod translator;
mod texp;


fn main(){
    let cond = lang::bool(false);
    let e1 = lang::num(1);
    let e2 = lang::num(2);
    let tert = lang::exp_3_arg_ctor(cond, e1, e2, lang::Exp::Tertiary);

    match *tert {
        lang::Exp::Num(_) => todo!(),
        lang::Exp::Bool(_) => todo!(),
        lang::Exp::Plus(_, _) => todo!(),
        lang::Exp::Subtr(_, _) => todo!(),
        lang::Exp::Mult(_, _) => todo!(),
        lang::Exp::And(_, _) => todo!(),
        lang::Exp::Or(_, _) => todo!(),
        lang::Exp::Neg(_) => todo!(),
        lang::Exp::Tertiary(_, _, z) => println!("{:#?}", z),
        lang::Exp::Ife(_, _, _) => todo!(),
        lang::Exp::Eq(_, _) => todo!(),
        lang::Exp::Neq(_, _) => todo!(),
        lang::Exp::Val(_) => todo!(),
        lang::Exp::Nil => todo!(),
        lang::Exp::Mat(_, _) => todo!(),
    }
}

#[test]
fn test_lang (){
    println!()
}