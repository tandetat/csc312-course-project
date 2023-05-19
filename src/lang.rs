use std::{collections::HashMap};


#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exp {
    Num(i32),
    Bool(bool),
    Plus(Box<Exp>, Box<Exp>),
    Subtr(Box<Exp>, Box<Exp>),
    Mult(Box<Exp>, Box<Exp>),
    And(Box<Exp>, Box<Exp>),
    Or(Box<Exp>, Box<Exp>),
    Neg(Box<Exp>),
    Var(String),
    Ife(Box<Exp>, Box<Exp>, Box<Exp>),
    Eq(Box<Exp>, Box<Exp>),
    Neq(Box<Exp>, Box<Exp>),
    Nil,
    Mat(Box<Pattern>, Box<Exp>),
    Records(HashMap<String, Box<Exp>>),
    List(Vec<Box<Exp>>),
    // Lambda(Vec<String>, Vec<Type>, Box<Exp>)
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Let(Vec<String>, Type, Box<Exp>),
    Exp(Box<Exp>),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Num(i32),
    Bool(bool),
    Nil,
    Rec(HashMap<String, Box<Value>>),
    List(Vec<Box<Value>>)
    // Lambda(Vec<String>, Vec<Type>)
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pattern {
    Lp(Vec<Box<Pattern>>),
    Var(String),
    Val(Value),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Num,
    Bool,
    Nil,
    // Lambda(Vec<String>, Vec<Type>),
    Rec(HashMap<String, Box<Type>>),
    List(Vec<Box<Type>>)
}
#[derive(Debug, Clone)]
pub struct Ctx {
    pub(crate) outer: Option<Box<Ctx>>,
    pub(crate) bindings: HashMap<String, Type>,
}

impl Ctx {
    pub fn has(&self, x: String) -> bool {
        if let Some(e) = self.outer.as_deref() {
            self.bindings.contains_key(&x) | (e.to_owned()).has(x)
        }else {
            self.bindings.contains_key(&x)
        }
    }
   pub fn get(&self, x: String)-> Type {
        if self.bindings.contains_key(&x) {
            return self.bindings.get(&x).unwrap().clone()
        }
    else {
        if let Some(e) = self.outer.as_deref(){
            return (e.to_owned()).get(x);
        } 
        else {
            panic!("Runtime error: unbound variable '${x}'");
        }
    }
}

pub fn set (&mut self, x: String, t: Type ) {
    if self.bindings.contains_key(&x) {
        panic!("Runtime error:  redefinition of variable '${x}'");
    }
    else {
        self.bindings.insert(x.to_string(), t);
    }
}

pub fn update (&mut self, x: String, t: Type) {
    if self.bindings.contains_key(&x) {
        self.bindings.insert(x.to_string(), t);
    } else if let Some(e) =  self.outer.as_mut() {
        (e.to_owned()).update(x, t);
    } else {
        panic!("Runtime error:  redefinition of variable '${x}'");
    }
}

pub fn extend_unit(&self, x: String, t: Type) -> Ctx {
    Ctx {outer: Some(Box::new(self.to_owned())), bindings: HashMap::from([(x, t)]) }
}

pub fn extend_list(&self, xl: Vec<String>, tl: Vec<Type>) -> Ctx {
    // Some slick functional stuff in the bindings side
Ctx {outer: Some(Box::new(self.to_owned())), bindings: xl.into_iter().zip(tl.into_iter()).collect::<HashMap<_, _>>()}
}
}

#[derive(Debug, Clone)]
pub struct Env {
    pub(crate) outer: Option<Box<Env>>,
    pub(crate) bindings: HashMap<String, Value>,
}

impl Env {
    pub fn has(&self, x: String) -> bool {
        if let Some(e) = self.outer.as_deref() {
            self.bindings.contains_key(&x) | (e.to_owned()).has(x)
        }else {
            self.bindings.contains_key(&x)
        }
    }
   pub fn get(&self, x: String)-> Value {
        if self.bindings.contains_key(&x) {
            return self.bindings.get(&x).unwrap().clone()
        }
    else {
        if let Some(e) = self.outer.as_deref(){
            return (e.to_owned()).get(x);
        } 
        else {
            panic!("Runtime error: unbound variable '${x}'");
        }
    }
}

pub fn set (&mut self, x: String, v: Value ) {
    if self.bindings.contains_key(&x) {
        panic!("Runtime error:  redefinition of variable '${x}'");
    }
    else {
        self.bindings.insert(x.to_string(), v);
    }
}

pub fn update (&mut self, x: String, v: Value) {
    if self.bindings.contains_key(&x) {
        self.bindings.insert(x.to_string(), v);
    } else if let Some(e) =  self.outer.as_mut() {
        (e.to_owned()).update(x, v);
    } else {
        panic!("Runtime error:  redefinition of variable '${x}'");
    }
}

pub fn extend_unit(&self, x: String, v: Value) -> Env {
    Env {outer: Some(Box::new(self.to_owned())), bindings: HashMap::from([(x, v)]) }
}

pub fn extend_list(&self, xl: Vec<String>, vl: Vec<Value>) -> Env {
    // Some slick functional stuff in the bindings side
Env {outer: Some(Box::new(self.to_owned())), bindings: xl.into_iter().zip(vl.into_iter()).collect::<HashMap<_, _>>()}
}
}


pub fn stmt_exp(exp: Box<Exp> )-> Box<Statement> {
    Box::new(Statement::Exp(exp))
}
pub fn stmt_let(strs: Vec<String>, t: Type, exp: Box<Exp>) -> Box<Statement> {
    Box::new(Statement::Let(strs,t, exp))
}
pub fn num(value: i32) -> Box<Exp> {
    Box::new(Exp::Num(value))
}
pub fn pat_Lp(vec: Vec<Box<Pattern>>) -> Box<Pattern> {
    Box::new(Pattern::Lp(vec))
}
pub fn pat_var(s:String) -> Box<Pattern> {
    Box::new(Pattern::Var(s))
}
pub fn pat_val(v:Value) -> Box<Pattern> {
    Box::new(Pattern::Val(v))
}
pub fn exp_to_pat(e: Box<Exp>) -> Box<Pattern> {
    match *e {
        Exp::Num(n) =>   pat_val(Value::Num(n)),
        Exp::Bool(b) => pat_val(Value::Bool(b)),
        Exp::Plus(_, _) |
        Exp::Subtr(_, _) |
        Exp::Mult(_, _) |
        Exp::And(_, _) |
        Exp::Or(_, _) |
        Exp::Neg(_) |
        Exp::Ife(_, _, _) |
        Exp::Eq(_, _) |
        Exp::Neq(_, _) => panic!("Error parsing: only values, variables, and match expressions are patterns"),
        Exp::Var(x) =>  pat_var(x),
        Exp::Nil =>   pat_val(Value::Nil),   
        Exp::Mat(p, e) => panic!("Error parsing: you have a wrong match in expression {}", pretty_print_exp(*e)),
        Exp::Records(_) => todo!(),
        Exp::List(l) =>  pat_Lp(l.into_iter().map(exp_to_pat).collect()),
    }
}

pub fn exp_lst(lst: Vec<Box<Exp>>) -> Box<Exp> {
    Box::new(Exp::List(lst))
}
pub fn val_lst(lst: Vec<Box<Value>>) -> Box<Value> {
    Box::new(Value::List(lst))
}
pub fn type_lst(lst: Vec<Box<Type>>) -> Box<Type> {
    Box::new(Type::List(lst))
}

pub fn exp_nil() -> Box<Exp> {
    Box::new(Exp::Nil)
}
pub fn exp_rec(fields: HashMap<String, Box<Exp>>) -> Box<Exp> {
    Box::new(Exp::Records(fields))
}
pub fn val_rec(fields: HashMap<String, Box<Value>>) -> Box<Value> {
    Box::new(Value::Rec(fields))
}
pub fn typ_rec(fields: HashMap<String, Box<Type>>) -> Box<Type> {
    Box::new(Type::Rec(fields))
}
pub fn bool(val: bool) -> Box<Exp> {
    Box::new(Exp::Bool(val))
}
// pub fn lambda(vars: Vec<String>, types: Vec<Type>, e:Box<Exp>) -> Box<Exp>{
//     Box::new(Exp::Lambda(vars,types, e))
// }
pub fn plus(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Plus)
}
pub fn subtr(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Subtr)
}
pub fn mult(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    // Box::new(Exp::Mult(e1, e2))
    exp_2_arg_ctor(e1, e2, Exp::Mult)
}
pub fn and(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::And)
}
pub fn or(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Or)
}
pub fn neg(b: Box<Exp>) -> Box<Exp> {
    Box::new(Exp::Neg(b))
}
pub fn var(key:String) -> Box<Exp> {
    Box::new(Exp::Var(key))
}
pub fn ife(cond: Box<Exp>, e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_3_arg_ctor(cond, e1, e2, Exp::Ife)
}
pub fn eq(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Eq)
}
pub fn neq(e1: Box<Exp>, e2: Box<Exp>) -> Box<Exp> {
    exp_2_arg_ctor(e1, e2, Exp::Neq)
}
pub fn mat(p: Box<Pattern>, e: Box<Exp>) -> Box<Exp> {
    Box::new(Exp::Mat(p, e))
}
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

pub fn type_from_str(s: String) -> Box<Type> {
    match s.as_str() {
        "num" => Box::new(Type::Num), 
        "bool" => Box::new(Type::Bool), 
        "nil" => Box::new(Type::Nil), 
        &_ => panic!("Error static typechecking: {s} is not a type.")
    }
}
pub fn pretty_print_exp(e: Exp) -> String{
    match e {
        Exp::Num(n) => n.to_string(),
        Exp::Bool(b) => b.to_string(),
        Exp::Plus(e1, e2) => pretty_p_2arg(" + ", e1, e2),
        Exp::Subtr(e1, e2) => pretty_p_2arg(" - ", e1, e2),
        Exp::Mult(e1, e2) => pretty_p_2arg(" * ", e1, e2),
        Exp::And(e1, e2) => pretty_p_2arg(" && ", e1, e2),
        Exp::Or(e1, e2) => pretty_p_2arg(" || ", e1, e2),
        Exp::Neg(e1) => {
        let mut str = String::from("!");
        
         str.push_str(&pretty_print_exp(*e1));

         str

        }
        Exp::Ife(cond, then, el) => {
            let mut str = String::from("if ");
            let str1 = pretty_print_exp(*cond).to_owned();
            str.push_str(&str1);
            str.push_str(" then ");
            let str2 = pretty_print_exp(*then).to_owned();
            str.push_str(&str2);
            str.push_str(" else ");
            let str3 = pretty_print_exp(*el).to_owned();
            str.push_str(&str3);
            str
        },
        Exp::Eq(e1, e2) => pretty_p_2arg(" == ", e1, e2),
        Exp::Neq(e1, e2) => pretty_p_2arg(" != ", e1, e2),
        Exp::Nil => String::from("null"),
        Exp::Mat(p, e1) => {
            let mut sp  = pretty_print_pat(*p).to_owned();
            let s = pretty_print_exp(*e1).to_owned();
            sp.push_str( " = ");
            sp.push_str(&s);
            sp
        },
        Exp::Var(x) => x,
        Exp::Records(fields) => {
            let mut str = fields.into_iter().fold(String::from("{\n"), |mut init, (s, exp)| {
                init.push_str("\u{0020}\u{0020}\u{0020}\u{0020}"); // 4 space characters
                init.push_str(&format!("{} : {}", s.as_str(), pretty_print_exp(*exp.to_owned())));
                init.push('\n');
                init
            });
            str.push('}');
            str
        }
        Exp::List(l) => {
            let mut str = l.into_iter().fold(String::from("[ "), |mut init, exp| {
                init.push_str(&format!("{}, ",pretty_print_exp(*exp.to_owned())));
                init
            });
            str.push(']');
            str
        },
    }
}
pub fn pretty_print_stmt (s: Statement) -> String {
    match s {
        Statement::Let(x,t, e) =>  {
            if x.len() == 1 {
                let var = x[0].to_owned();

                format!("let {}: {} = {}", var, pretty_print_t(t), pretty_print_exp(*e.to_owned()))
            } else {
                let iter = x.into_iter();
                let mut str = iter.fold(String::from("let [ "), |mut init, s| {
                        init.push_str(&format!("{}, ",s));
                        init
                    });
                str.push_str(" ] : ");
                str.push_str(&pretty_print_t(t));
                str.push_str(" = ");
                str.push_str(&pretty_print_exp(*e));
                str
            }
        },
        Statement::Exp(e) => pretty_print_exp(*e.to_owned()),
    }
}
fn pretty_p_2arg(op: &str, e1: Box<Exp>, e2: Box<Exp> ) -> String{
    let mut str1 = pretty_print_exp(*e1).to_owned();
    let str2 = pretty_print_exp(*e2).to_owned();
    str1.push_str(op);
    str1.push_str(&str2);
    str1
}

pub fn pretty_print_t(t:Type) -> String {
    match t {
        Type::Num => String::from("num"),
        Type::Bool => String::from("bool"),
        Type::Nil => String::from("nil"),
        Type::Rec(fields) => {
            let mut str = fields.into_iter().fold(String::from("{\n"), |mut init, (s, t)| {
                init.push_str("\u{0020}\u{0020}\u{0020}\u{0020}");
                init.push_str(&format!("{} : {}", s.as_str(), pretty_print_t(*t.to_owned())));
                init.push('\n');
                init
            });
            str.push('}');
            str
        }
        Type::List(l) =>  {
            let mut str = l.into_iter().fold(String::from("[ "), |mut init, t| {
                init.push_str(&format!("{}, ",pretty_print_t(*t.to_owned())));
                init
            });
            str.push(']');
            str
        },
}
}
pub fn pretty_print_pat(p: Pattern) -> String {
    match p {
        Pattern::Lp(vec) => {
           let mut str = vec.iter().fold( String::from("["), |mut init, pat| {
                init.push_str(pretty_print_pat(*pat.to_owned()).as_str());
                init.push_str(", ");
                init
            });
            str.push_str("]");
            str
        },
        Pattern::Var(s) => s,
        Pattern::Val(v) => pretty_print_val(v),
    }
}

pub fn pretty_print_val(v: Value) -> String {
    match v {
        Value::Num(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Nil => String::from("null"),
        Value::Rec(fields) => {
            let mut str = fields.into_iter().fold(String::from("{\n"), |mut init, (s, v)| {
                init.push_str("\u{0020}\u{0020}\u{0020}\u{0020}");
                init.push_str(&format!("{} : {}", s.as_str(), pretty_print_val(*v.to_owned())));
                init.push('\n');
                init
            });
            str.push('}');
            str
        }
        Value::List(l) => {
            let mut str = l.into_iter().fold(String::from("[ "), |mut init, v| {
                init.push_str(&format!("{}, ",pretty_print_val(*v.to_owned())));
                init
            });
            str.push(']');
            str
        },
    }
}