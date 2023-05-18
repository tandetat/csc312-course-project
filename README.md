[![Open in Codespaces](https://classroom.github.com/assets/launch-codespace-f4981d0f882b2a3f0472912d15f9806d57e124e0fc890972558857b51b24a6f9.svg)](https://classroom.github.com/open-in-codespaces?assignment_repo_id=10154056)
# Individual Project Diogo T.T

This repository/assignment is a starting point for your semester-long, individual language implementation project.
Over the course of the semester, we will introduce various milestones prompting you to add to your implementation.
You should complete all of your work in this repository, using good `git` practices throughout development, _e.g._, commiting and pushing changes periodically
If you need help with using Git, check out this [Mini-course/repository on using Git and Github](https://github.com/csc312-grinnell/github-starter-course).


## Prerequisites

Have Rust and Cargo installed

## Buil Commands

For testing: `cargo test`

For compiling: `cargo build`

For analyzing errors without building object files : `cargo check`
 
For running : `cargo run`


## Project Proposal

My language (insert name I have't come up with it) is a staticically typed (general purpose?) programming language that has a TS-like syntax but featuring Elixir style pattern matching and Rust's Option type.

### Use cases

While I don't pretend to make anything fancy memory-wise, I think that having a function with
a simple and effective syntax while also adopting some interesting features from other languages
will provide an interesting general option. I don't see any niche (at least right now) in which this
language would excel on top of others.

### Motivation

I like TS syntax and I find Elixir's pattern matching intersting. I also thinking Rust's choice of having Option
as an algebraic data type is interesting. So, why not combine those three things into one language and see what I get? 

## Preliminary Formal Grammar

```
t ::= num | bool | [t1, t2, ..., tn] => t2
e ::=  x | option<t> | num | bool | e1 + e2 | e1 - e2 | e1 && e2 | e1 || e2 | !e | if e1 then e2 else e3| e1 == e2 | e1 != e2 | e1 = e2 | ([x1, x2, ..., xn]: [t1, t2, ..., tn] ) => e

statement: let x: t = e
val = num | bool | (x: t) => e
* Precendence:
* statements 
 * val | ()
 * 
 * + | - | ! 
 * *
 * == | !=
 * && | ||
 * if then else
 * let | = | 
 * ...

e1 : num
e2 : num
-------------
e1 + e2 : num

e1 : num
e2 : num
-------------
e1 - e2 : num

e1 : num
e2 : num
-------------
e1 * e2 : num

e1 : bool
e2 : bool
-------------
e1 && e2 : bool

e1 : bool
e2 : bool
-------------
e1 || e2 : bool

e1 : bool
e2 : num | bool
e3 : num | bool
-------------
e1 ? e2 : e3 : num | bool

e1 : num
e2 : num
-------------
e1 == e2 : bool

e1 : num
e2 : num
-------------
e1 != e2 : bool

e1 : pattern
e2 : exp
-------------
e1 = e2 : exp

alpha = x | _
p ::= C alpha1 alpha2 ... alpha n
```

