use clap::Parser;
use logic_programming::parser::*;
use logic_programming::unification::*;
use std::fs;
use std::process;
use std::rc::Rc;

/// A simple logic programming interpreter
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The file containing the logic program
    #[arg(short, long)]
    rules: Vec<String>,

    /// The string to evaluate
    #[arg(short, long)]
    evaluate_string: String,

    /// print knowledge base
    #[arg(short, long, default_value_t = false)]
    print_kb: bool,
}

#[derive(Debug, Clone)]
struct Term {
    env: Env,
    t: Rc<AST>,
}

impl Term {
    fn new(env: Env, t: Rc<AST>) -> Self {
        Term { env, t }
    }

    fn env(&self) -> Env {
        self.env.clone()
    }

    fn expand(&self) -> Rc<AST> {
        expand(&self.env, self.t.clone())
    }
}

struct KnowledgeBase {
    definitions: Vec<Rc<AST>>,
}

impl KnowledgeBase {
    fn new() -> Self {
        KnowledgeBase {
            definitions: Vec::new(),
        }
    }

    fn add_definition(&mut self, definition: Rc<AST>) {
        self.definitions.push(definition);
    }

    fn find_match(&self, term: Term) -> Vec<Term> {
        let mut r = vec![];
        for definition in &self.definitions {
            match &*(definition.clone()) {
                AST::Definition(ast, ast1) => {
                    match unify(ast.clone(), term.t.clone()) {
                        Some(env) => {
                            let exp = expand(&env, ast.clone());
                            let exp1 = expand(&env, ast1.clone());
                            // println!(">>> {:?}", exp);
                            let rr = self.find_match(Term::new(Env::new(), exp1.clone()));
                            for x in rr {
                                let t = Term::new(x.env(), exp.clone());
                                // let expanded = x.expand();
                                //println!("<<< {:?}", x);
                                r.push(t);
                            }
                            // r.push(Term::new(env, ast1.clone()))
                        }
                        None => {}
                    }
                }
                _ => match unify(definition.clone(), term.t.clone()) {
                    Some(env) => r.push(Term::new(env, definition.clone())),
                    None => {}
                },
            }
        }
        r
    }
}

impl std::fmt::Display for KnowledgeBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for definition in &self.definitions {
            write!(f, "\n    {:?}", definition)?;
        }
        writeln!(f, "\n----")?;
        Ok(())
    }
}

fn main() -> Result<(), String> {
    let args = Args::parse();
    let evaluate_string = &args.evaluate_string;
    let print_kb = args.print_kb;

    let mut kb = KnowledgeBase::new();
    for filename in args.rules.iter() {
        let content = match fs::read_to_string(filename) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Error reading file {}: {}", filename, e);
                process::exit(1);
            }
        };
        if let Ok(AST::KnowledgeBase(r)) = parse_string(&content) {
            for definition in r {
                kb.add_definition(definition.clone());
            }
        } else {
            eprintln!("Error parsing file {}: Invalid syntax", filename);
            process::exit(1);
        }
    }
    if print_kb {
        println!("Knowledge Base: {:}", kb);
    }

    if let AST::KnowledgeBase(mut e) = parse_string(&evaluate_string).map_err(|x| x.to_string())? {
        let target_term = Term::new(Env::new(), e.remove(0));
        println!("Target term: {:?}", target_term.t);
        let _x = kb.find_match(target_term);
        for x in _x {
            let expanded = x.expand();
            println!(" {:?}", expanded);
        }
    }

    Ok(())
}
