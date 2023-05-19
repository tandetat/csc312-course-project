use crate::lang::{self, Statement, Value, Env, Exp,Ctx, Type, pretty_print_t, typ_rec, Pattern, pretty_print_exp, pretty_print_pat};

pub fn typecheck_stmt(ctx: Box<Ctx>, s: Statement) -> (Box<Ctx>, Type) {
    match s {
        Statement::Let(x, t, e) => 
        {
            let t_e = typecheck_e(ctx.to_owned(), e);
            if t_e == t {
                let ctx_new = Box::new(ctx.extend_unit(x, t.to_owned()));
                (ctx_new, t)
            } else {
                panic!("Error static typechecking: expression and type annotation types do not match");
            }
           
        },
        Statement::Exp(e) => (ctx.to_owned(), typecheck_e(ctx, e)),
    }
}

fn typecheck_p(ctx: Box<Ctx>, p: Box<Pattern>) -> Type {
    match *p {
        Pattern::Lp(_) => todo!(),
        Pattern::Var(x) => ctx.get(x),
        Pattern::Val(v) => 
        {
            match v {
                Value::Num(_) => Type::Num,
                Value::Bool(_) => Type::Bool,
                Value::Nil => Type::Nil,
                Value::Rec(_) => todo!(),
            }
        },
    }
}
fn typecheck_e(ctx: Box<Ctx>, e: Box<Exp>) -> Type {
   match *e {
    Exp::Num(_) => Type::Num,
    Exp::Bool(_) => Type::Bool,
    Exp::Plus(e1, e2) | Exp::Subtr(e1, e2) | Exp::Mult(e1, e2) => {
        let t1 = typecheck_e(ctx.to_owned(), e1);
        let t2 = typecheck_e(ctx.to_owned(), e2);

        if let (Type::Num, Type::Num) = (t1.to_owned(), t2.to_owned()) {
            Type::Num
        }
        else {
            panic!("Error static typechecking: {} or {} are not the expected types for numerical operations.", pretty_print_t(t1.to_owned()), pretty_print_t(t2.to_owned()))
        }
    },
    Exp::And(e1, e2) |  Exp::Or(e1, e2) => {
        let t1 = typecheck_e(ctx.to_owned(), e1);
        let t2 = typecheck_e(ctx.to_owned(), e2);

        if let (Type::Bool, Type::Bool) = (t1.to_owned(), t2.to_owned()) {
            Type::Bool
        }
        else {
            panic!("Error static typechecking: {} or {} are not the expected types for numerical operations.", pretty_print_t(t1.to_owned()), pretty_print_t(t2.to_owned()))
        }
    },
    Exp::Neq(e1, e2) | Exp::Eq(e1, e2) => {
        let t1 = typecheck_e(ctx.to_owned(), e1);
        let t2 = typecheck_e(ctx.to_owned(), e2);

        if t1.to_owned() == t2.to_owned() {
             Type::Bool 
        }
        else {
            panic!("Types {}, {} are not comparable", pretty_print_t(t1.to_owned()), pretty_print_t(t2.to_owned()))
        }
    },
    Exp::Neg(exp) => {
        let t = typecheck_e(ctx, exp);

        if let Type::Bool = t {
            Type::Bool
        }
        else {
            panic!("Error static typechecking: {} is not the expected type for negation.", pretty_print_t(t.to_owned()))
        }
    },
    Exp::Var(x) => {
        (*ctx).get(x)
    },
    Exp::Ife(cond, then, els) => {
        
        let t_c  = typecheck_e(ctx.to_owned(), cond);
        let t_t  = typecheck_e(ctx.to_owned(), then);
        let t_e: Type  = typecheck_e(ctx.to_owned(), els);

        if let Type::Bool = t_c.to_owned() {
            if t_t.to_owned() == t_e.to_owned() {
               t_t.to_owned()
            }
            else {
                panic!("Error static typechecking: then and else clauses of if statement have different types {}, {}.", pretty_print_t(t_t.to_owned()), pretty_print_t(t_e.to_owned()))
            }
        } 
        else {
            panic!("Error static typechecking: {} is not the expected type for the conditional in an if statement.", pretty_print_t(t_c.to_owned()))
        }
    },
    Exp::Nil => Type::Nil,
    Exp::Mat(p, exp) => {
        let t_p = typecheck_p(ctx.to_owned(), p.to_owned());
        let t_e = typecheck_e(ctx.to_owned(), exp.to_owned());
        if t_p == t_e {
            t_p
        } else {
            panic!("Error static typechecking: pattern {} has different type than {}", pretty_print_pat(*p), pretty_print_exp(*exp.to_owned()))
        }
    },
    Exp::Records(fields) => *typ_rec(fields.into_iter().map(|(s,e)| (s, Box::new(typecheck_e(ctx.to_owned(), e)))).collect()),
}
}