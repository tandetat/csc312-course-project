#[derive(Debug, Clone)]
pub enum Exp {
    Num(i32),
    Bool(bool),
    Plus(Box<Exp>, Box<Exp>),
    Subtr(Box<Exp>, Box<Exp>),
    // Mult(Box<Exp>, Box<Exp>),
    And(Box<Exp>, Box<Exp>),
    Or(Box<Exp>, Box<Exp>),
    Neg(Box<Exp>),
    // Tertiary(Box<Exp>, Box<Exp>, Box<Exp>),
    Ife(Box<Exp>, Box<Exp>, Box<Exp>),
    Eq(Box<Exp>, Box<Exp>),
    Neq(Box<Exp>, Box<Exp>),
    // Val(Box<Exp>),
    // Nil,
    // Mat(Box<Pattern>, Box<Exp>),
}
pub enum Value {
    Num(i32),
    Bool(bool),
}
// #[derive(Debug, Clone)]
// pub enum Pattern {
//     Val(Box<Pattern>),
//     Nil,
//     Var(String),
// }
pub fn num(value: i32) -> Box<Exp> {
    Box::new(Exp::Num(value))
}
// pub fn exp_val(value: Box<Exp>) -> Box<Exp> {
//     Box::new(Exp::Val(value))
// }
// pub fn pat_val(value: Box<Pattern>) -> Box<Pattern> {
//     Box::new(Pattern::Val(value))
// }
// pub fn exp_nil() -> Box<Exp> {
//     Box::new(Exp::Nil)
// }
// pub fn pat_nil() -> Box<Pattern> {
//     Box::new(Pattern::Nil)
// }
pub fn bool(val: bool) -> Box<Exp> {
    Box::new(Exp::Bool(val))
}
pub fn plus(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Plus)
}
pub fn subtr(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Subtr)
}
// pub fn mult(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
//     // Box::new(Exp::Mult(e1, e2))
//     exp_2_arg_ctor(e1, e2, Exp::Mult)
// }
pub fn and(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::And)
}
pub fn or(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Or)
}
pub fn neg(b: Box<Exp>) -> Box<Exp> {
    Box::new(Exp::Neg(b))
}
// pub fn tertiary(cond: Box<Exp>, e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
//     exp_3_arg_ctor(cond, e1, e2, Exp::Tertiary)
// }
pub fn ife(cond: Box<Exp>, e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_3_arg_ctor(cond, e1, e2, Exp::Ife)
}
pub fn eq(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Eq)
}
pub fn neq(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Neq)
}
// pub fn mat(p: Box<Pattern>, e: Box<Exp>) -> Box<Exp> {
//     Box::new(Exp::Mat(p, e))
// }
pub fn exp_2_arg_ctor(
    arg1: Box<Exp>,
    arg2: Box<Exp>,
    constr: impl Fn(Box<Exp>, Box<Exp>) -> Exp,
) -> Box<Exp> {
    Box::new(constr(arg1, arg2))
}
pub fn exp_3_arg_ctor(
    arg1: Box<Exp>,
    arg2: Box<Exp>,
    arg3: Box<Exp>,
    constr: impl Fn(Box<Exp>, Box<Exp>, Box<Exp>) -> Exp,
) -> Box<Exp> {
    Box::new(constr(arg1, arg2, arg3))
}
