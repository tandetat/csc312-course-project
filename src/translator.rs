use std::collections::HashMap;

use crate::lang;
use crate::lexer;
use crate::texp;
use regex::Regex;

pub fn wrap_1_arg_ctor(
    ctor: impl Fn(Box<lang::Exp>) -> Box<lang::Exp>,
) -> impl Fn(Vec<lang::Exp>) -> lang::Exp {
    move |args| *ctor(Box::new(args[0].clone()))
}
pub fn wrap_2_arg_ctor(
    ctor: impl Fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>,
) -> impl Fn(Vec<lang::Exp>) -> lang::Exp {
    move |args| *ctor(Box::new(args[0].clone()), Box::new(args[1].clone()))
}
pub fn wrap_3_arg_ctor(
    ctor: impl Fn(Box<lang::Exp>, Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>,
) -> impl Fn(Vec<lang::Exp>) -> lang::Exp {
    move |args| *ctor(Box::new(args[0].clone()), Box::new(args[1].clone()), Box::new(args[2].clone()))
}

pub fn translate_exp(e: &texp::TExp)-> lang::Exp {
    let digits_regex = Regex::new(r"/\d+$/").unwrap();
    match e {
        &texp::TExp::Atom(str) => {
            if str == "true" {
                return *lang::bool(true)
            }
            else if str == "false" {
                return *lang::bool(false)
            }
            else if digits_regex.is_match(str) {
                return *lang::num(str.parse().unwrap())
            }
    //         else {
    //             //         // N.B., any other chunk of text will be considered a variable
    //                     // return L.evar(e.value)
    // }
},
        texp::TExp::TList(exps) => {
            if exps.len() == 0 {
                panic!("Parse error: empty expression list encountered")
            }
            else {
                let head = exps[1].clone();
                let mut args:Vec<texp::TExp> = Vec::new();
                args.push(exps[0].clone());
                exps[2..].iter().for_each(|exp | args.push(exp.clone()));
                

                match head {
                    texp::TExp::Atom(val) => {
                        let mut ctor; 
                        match val {
                            "+"  => ctor = wrap_2_arg_ctor(lang::plus as fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>),
                            "-" => ctor = wrap_2_arg_ctor(lang::subtr as fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>),
                            "*" => ctor = wrap_2_arg_ctor(lang::mult as fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>),
                            "==" => ctor = wrap_2_arg_ctor(lang::eq as fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>),
                            "!=" => ctor = wrap_2_arg_ctor(lang::neq as fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>),
                            "&&" => ctor = wrap_2_arg_ctor(lang::and as fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>),
                            "||" => ctor = wrap_2_arg_ctor(lang::or as fn(Box<lang::Exp>, Box<lang::Exp>) -> Box<lang::Exp>),
                            
                            
// | "subtr" | "mult" | "eq" | "neq" | "and" | "or"
                            &_ => panic!("Erro Parsing")
                        }
                        return ctor(args.iter().map(| e |translate_exp(e)).collect())
                    },
                    texp::TExp::TList(_) => panic!("Parse error: identifier expected at head of operator/form"),
                }
            }
        }
}
    return lang::Exp::Num(1)
  }
//  
//    else if (operatorMap.has(head.value)) {
//         return operatorMap.get(head.value)!.ctor(args.map(translateExp))
//       } else {
//         throw new Error(`Parse error: invalid operator given '${head.value}'`)
//       }
//     }
//   }

// /** @return `f` but as a function that takes an array instead of 1 argument */
// function wrap1<T> (f: (_x: T) => T): (_args: T[]) => T {
//     return (args) => f(args[0])
//   }
  
//   /** @return `f` but as a function that takes an array instead of 2 arguments */
//   function wrap2<T> (f: (_x1: T, _x2: T) => T): (args: T[]) => T {
//     return (args) => f(args[0], args[1])
//   }
  
//   /** @return `f` but as a function that takes an array instead of 3 arguments */
//   function wrap3<T> (f: (_x1: T, _x2: T, _x3: T) => T): (args: T[]) => T {
//     return (args) => f(args[0], args[1], args[2])
//   }
  
//   /** An entry of the operator table. */
//   type OpEntry = { arity: number, ctor: (_args: L.Exp[]) => L.Exp }
  
//   /** A mapping from function symbols to AST constructors for those functions */
//   const operatorMap: Map<string, OpEntry> =
//     new Map([
//       ['not', { arity: 1, ctor: wrap1(L.not) }],
//       ['+', { arity: 2, ctor: wrap2(L.plus) }],
//       ['=', { arity: 2, ctor: wrap2(L.eq) }],
//       ['and', { arity: 2, ctor: wrap2(L.and) }],
//       ['or', { arity: 2, ctor: wrap2(L.or) }],
//       ['if', { arity: 3, ctor: wrap3(L.ife) }]
//     ])
  
//   /** @returns the expression parsed from the given s-expression. */
//   export function translateExp(e: S.Sexp): L.Exp {
//     if (e.tag === 'atom') {
//       if (e.value === 'true') {
//         return L.bool(true)
//       } else if (e.value === 'false') {
//         return L.bool(false)
//       } else if (/\d+$/.test(e.value)) {
//         return L.num(parseInt(e.value))
//       } else {
//         // N.B., any other chunk of text will be considered a variable
//         return L.evar(e.value)
//       }
//     } else if (e.exps.length === 0) {
//       throw new Error('Parse error: empty expression list encountered')
//     } else {
//       const head = e.exps[0]
//       const args = e.exps.slice(1)
//       if (head.tag !== 'atom') {
//         throw new Error('Parse error: identifier expected at head of operator/form')
//       } else if (operatorMap.has(head.value)) {
//         return operatorMap.get(head.value)!.ctor(args.map(translateExp))
//       } else {
//         throw new Error(`Parse error: invalid operator given '${head.value}'`)
//       }
//     }
//   }
  
//   export function translateStmt(e: S.Sexp): L.Stmt {
//     if (e.tag === 'atom') {
//       throw new Error(`Parse error: an atom cannot be a statement: '${e.value}'`)
//     } else {
//       const head = e.exps[0]
//       const args = e.exps.slice(1)
//       if (head.tag !=='atom') {
//         throw new Error('Parse error: identifier expected at head of operator/form')
//       } else if (head.value === 'define') {
//         if (args.length !== 2) {
//           throw new Error(`Parse error: 'define' expects 2 argument but ${args.length} were given`)
//         } else if (args[0].tag !== 'atom') {
//           throw new Error("Parse error: 'define' expects its first argument to be an identifier")
//         } else {
//           return L.sdefine(args[0].value, translateExp(args[1]))
//         }
//       } else if (head.value === 'print') {
//         throw new Error(`Parse error: 'display' expects 1 argument but ${args.length} were given`)
//       } else {
//         return L.sprint(translateExp(args[0]))
//       }
//     }
//   }
  
//   export function translateProg(es: S.Sexp[]): L.Prog {
//     // TODO: implement me!
//     throw new Error('Unimplemented!')
//   }