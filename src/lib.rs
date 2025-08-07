pub mod parser {
    use std::rc::Rc;
    use std::vec;

    use santiago::grammar::Grammar;
    use santiago::lexer::{Lexeme, LexerRules};

    pub struct KnowledgeBase {
        // This is a placeholder for the KnowledgeBase struct.
        // You can define it according to your requirements.
    }

    #[derive(Debug, Clone)]
    pub enum AST {
        Name(String),
        Null,
        Property(Rc<AST>, Rc<AST>),
        // ValueProperty(Rc<AST>, Rc<AST>),
        KnowledgeBase(Vec<Rc<AST>>),
        Expressions(Vec<Rc<AST>>),
        ForAll(Rc<AST>, Rc<AST>),
        Equal(Rc<AST>, Rc<AST>),
        Definition(Rc<AST>, Rc<AST>),
        Variable(String),
        Value(Rc<AST>),
    }
    // impl AST {
    //     pub(crate) fn to_string(&self) -> String {
    //         match self {
    //             _ => todo!("AST to_string not implemented"),
    //         }
    //     }
    // }

    // fn strip_first_and_last(value: &str) -> &str {
    //     let mut chars = value.chars();
    //     chars.next();
    //     chars.next_back();
    //     chars.as_str()
    // }

    // fn empty(args: Vec<AST>) -> AST {
    //     println!("empty {:?}", args);
    //     AST::Null
    // }

    fn property(args: Vec<AST>) -> AST {
        AST::Property(Rc::new(args[0].clone()), Rc::new(args[2].clone()))
    }

    fn first(mut args: Vec<AST>) -> AST {
        args.remove(0)
    }

    fn value_expression(mut args: Vec<AST>) -> AST {
        let _ = args.remove(0);
        AST::Value(Rc::new(args.remove(0)))
    }

    // fn second(mut args: Vec<AST>) -> AST {
    //     args.remove(1)
    // }

    fn empty_lex(_: &[&Rc<Lexeme>]) -> AST {
        AST::Null
    }

    fn new_knowledge_base(_: Vec<AST>) -> AST {
        AST::KnowledgeBase(vec![])
    }

    fn expand_knowledge_base(mut args: Vec<AST>) -> AST {
        let second = args.remove(1);
        match args.get_mut(0) {
            Some(AST::KnowledgeBase(kb)) => {
                kb.push(Rc::new(second));
                AST::KnowledgeBase(kb.to_vec())
            }
            _ => panic!("Expected KnowledgeBase in expand_knowledge_base"),
        }
    }

    // fn single_expr_list(args: Vec<AST>) -> AST {
    //     AST::Expressions(vec![Rc::new(args[0].clone())])
    // }

    // fn expand_expr_list(mut args: Vec<AST>) -> AST {
    //     let exprs = args.remove(2);
    //     if let AST::Expressions(ref mut list) = args[0] {
    //         list.push(Rc::new(exprs));
    //         AST::Expressions(list.to_vec())
    //     } else {
    //         panic!("Expected Expressions in expand_expr_list");
    //     }
    // }

    // fn cond_property(mut args: Vec<AST>) -> AST {
    //     let base = args.remove(0);
    //     let _dummy = args.remove(0); // This is the "lparen" token, which we ignore
    //     let value = args.remove(0);
    //     AST::ValueProperty(Rc::new(base), Rc::new(value))
    // }

    fn for_all(mut args: Vec<AST>) -> AST {
        let _all = args.remove(0);
        let name = args.remove(0);
        let _colon = args.remove(0);
        let expr = args.remove(0);

        AST::ForAll(Rc::new(name), Rc::new(expr))
    }

    fn equality(mut args: Vec<AST>) -> AST {
        let name = args.remove(0);
        let _eq = args.remove(0);
        let expr = args.remove(0);

        AST::Equal(Rc::new(name), Rc::new(expr))
    }

    fn definition(mut args: Vec<AST>) -> AST {
        let name = args.remove(0);
        let _eq = args.remove(0);
        let expr = args.remove(0);

        AST::Definition(Rc::new(name), Rc::new(expr))
    }

    fn name_or_variable(args: &[&Rc<Lexeme>]) -> AST {
        let name = args[0].raw.clone();
        if name.chars().next().unwrap().is_uppercase() {
            AST::Variable(name)
        } else {
            AST::Name(name)
        }
    }

    pub fn grammar() -> Grammar<AST> {
        santiago::grammar!(
            // "expr" => rules "name" "eq" "expr" => AST::Term;
            // "expr" => rules "name" "ne" "expr" => AST::Term;
            // "expr" => rules "name" "ge" "expr" => AST::Term;
            // "expr" => rules "expr" "and" "expr" => AST::Term;
            // "expr" => rules "expr" "or" "expr" => AST::Term;
            // "expr" => lexemes "INT" => |x| AST::Int(x[0].raw.parse::<i64>().unwrap());
            // "expr" => lexemes "TRUE" => |_| AST::Bool(true);
            // "expr" => lexemes "FALSE" => |_| AST::Bool(false);
            "assertion_list" => rules "assertion_list" "assertion" => expand_knowledge_base;
            "assertion_list" => rules => new_knowledge_base;
            "assertion" => rules "expr" => first;
            "assertion" => rules "expr" "def" "expr" => definition;
        "assertion" => rules "value" "expr" => value_expression;

            "expr" => rules "name" => first;
            // "expr" => rules "lparen" "expr" "rparen" => second;
            "expr" => rules "expr" "dot" "property" => property;
            "expr" => rules "lbracket" "name" "colon" "expr" "rbracket" => for_all;
            "expr" => rules "expr" "equals" "expr" => equality;
            // "expr_list" => rules "expr" "comma" "expr_list" => expand_expr_list;
            // "expr_list" => rules "expr" => single_expr_list;

            "property" => rules "name" => first;
            // "property" => rules "expr" "lparen" "expr" "rparen" => cond_property;


            // "expr" => lexemes "STR" => |x| {let value= x[0].raw.clone(); AST::Str(strip_first_and_last(value.as_str()).to_string())};
            "name" => lexemes "NAME"  => name_or_variable;
            // "eq" => lexemes "EQ" => |_| AST::Eq;
            // "ge" => lexemes "GE" => |x| AST::Operator(x[0].raw.clone());
            // "and" => lexemes "AND" => |x| AST::Operator(x[0].raw.clone());
            // "or" => lexemes "OR" => |x| AST::Operator(x[0].raw.clone());

            "dot" => lexemes "DOT" => empty_lex;
            "def" => lexemes "DEFINES" => empty_lex;
            "lparen" => lexemes "LPAREN" => empty_lex;
            "rparen" => lexemes "RPAREN" => empty_lex;
            "comma" => lexemes "COMMA" => empty_lex;
            "all" => lexemes "ALL" => empty_lex;
            "any" => lexemes "ANY" => empty_lex;
            "colon" => lexemes "COLON" => empty_lex;
            "equals" => lexemes "EQUALS" => empty_lex;
            "lbracket" => lexemes "LBRACKET" => empty_lex;
            "rbracket" => lexemes "RBRACKET" => empty_lex;
            "value" => lexemes "VALUE" => empty_lex;

            // Associativity::Left => rules "expr";
            // "ne" => lexemes "NE" => |x| AST::Operator(x[0].raw.clone());
            // "null" => lexemes "NULL" => |_| AST::Null;
            // "not" => lexemes "NOT" => |_| AST::Not;
            // "lparen" => lexemes "LPAREN" => |_| AST::LParen;
            // "rparen" => lexemes "RPAREN" => |_| AST::RParen;
            // "equals" => lexemes "EQUALS" => |_| AST::Equals;
            // "colon" => lexemes "COLON" => |_| AST::Colon;
            // "comma" => lexemes "COMMA" => |_| AST::Comma;
        )
    }
    pub fn lexer_rules() -> LexerRules {
        santiago::lexer_rules!(
            // One more sequential digits from 0 to 9 will be mapped to an "INT"
            "DEFAULT" | "COMMENT" = pattern r"#.*" => |lexer| lexer.skip();
            "DEFAULT" | "ALL" = string "all";
            "DEFAULT" | "ANY" = string "any";
            "DEFAULT" | "NAME" = pattern r"[a-zA-Z_][a-zA-Z0-9_]*";
            "DEFAULT" | "DOT" = string ".";
            "DEFAULT" | "LPAREN" = string "(";
            "DEFAULT" | "RPAREN" = string ")";
            "DEFAULT" | "DEFINES" = string ":-";
            "DEFAULT" | "VALUE" = string "?-";
            "DEFAULT" | "EQUALS" = string "=";
            "DEFAULT" | "COLON" = string ":";
            "DEFAULT" | "COMMA" = string ",";
            "DEFAULT" | "LBRACKET" = string "[";
            "DEFAULT" | "RBRACKET" = string "]";

            "DEFAULT" | "INT" = pattern r"-?[0-9]+";
            "DEFAULT" | "STR" = pattern r"'[^']*'";
            "DEFAULT" | "EQ" = string "eq";
            "DEFAULT" | "NE" = string "ne";
            "DEFAULT" | "GE" = string "ge";
            "DEFAULT" | "AND" = string "and";
            "DEFAULT" | "OR" = string "or";
            "DEFAULT" | "TRUE" = string "true";
            "DEFAULT" | "FALSE" = string "false";
            "DEFAULT" | "NULL" = string "null";
            "DEFAULT" | "NOT" = string "not";
            "DEFAULT" | "NAME" = pattern r"[a-zA-Z0-9_]+";
            // A literal "+" will be mapped to "PLUS"
            // Whitespace " " will be skipped
            "DEFAULT" | "WS" = pattern r"\s" => |lexer| lexer.skip();
        )
    }
    #[allow(unused)]
    fn translate(tree: &AST) -> KnowledgeBase {
        KnowledgeBase {}
    }

    pub fn parse_string(x: &str) -> Result<AST, String> {
        let lexer_rules = lexer_rules();
        match santiago::lexer::lex(&lexer_rules, &x) {
            Ok(lexemes) => {
                let grammar = grammar();
                // println!("LEX: {:#?}", lexemes);
                match santiago::parser::parse(&grammar, &lexemes) {
                    Ok(parse_trees) => {
                        // println!("parse trees: {}", parse_trees.len());
                        if parse_trees.is_empty() {
                            return Err("No parse trees found".to_string());
                        }
                        let tree = parse_trees[0].as_abstract_syntax_tree();
                        Ok(tree)
                    }
                    Err(e) => Err(format!("parser: {}", e))?,
                }
            }
            Err(e) => Err(format!("lexer: {}", e))?,
        }
    }
}
pub mod unification {
    use std::rc::Rc;

    use crate::parser::AST;
    pub type Env = std::collections::HashMap<String, AST>;

    fn unify_step(a: Rc<AST>, b: Rc<AST>, env: &mut Env) -> Option<()> {
        match (&*a, &*b) {
            (AST::Name(a_name), AST::Name(b_name)) => {
                if a_name == b_name {
                    Some(())
                } else {
                    None
                }
            }
            (AST::Variable(v), x) => {
                env.insert(v.clone(), x.clone());
                Some(())
            }
            (x, AST::Variable(v)) => {
                env.insert(v.clone(), x.clone());
                Some(())
            }
            (AST::Equal(left, right), AST::Equal(left2, right2)) => {
                unify_step(left.clone(), left2.clone(), env)?;
                unify_step(right.clone(), right2.clone(), env)?;
                Some(())
            }
            (AST::Property(base, value), AST::Property(base2, value2)) => {
                unify_step(base.clone(), base2.clone(), env)?;
                unify_step(value.clone(), value2.clone(), env)?;
                Some(())
            }
            _ => {
                // println!("undefined unification for: {:?} and {:?}", a, b);
                None
            }
        }
    }

    pub fn unify(a: Rc<AST>, b: Rc<AST>) -> Option<Env> {
        let mut env = Env::new();
        if unify_step(a.clone(), b.clone(), &mut env).is_some() {
            Some(env)
        } else {
            None
        }
    }

    pub fn expand(env: &Env, ast: Rc<AST>) -> Rc<AST> {
        match &*ast {
            AST::Variable(v) => {
                if let Some(value) = env.get(v) {
                    Rc::new(value.clone())
                } else {
                    ast.clone()
                }
            }
            AST::Property(base, value) => {
                let expanded_base = expand(env, base.clone());
                let expanded_value = expand(env, value.clone());
                Rc::new(AST::Property(expanded_base, expanded_value))
            }
            // AST::ValueProperty(base, value) => {
            //     let expanded_base = expand(env, base.clone());
            //     let expanded_value = expand(env, value.clone());
            //     Rc::new(AST::ValueProperty(expanded_base, expanded_value))
            // }
            AST::Name(_) => ast.clone(),
            AST::Equal(left, right) => {
                let expanded_left = expand(env, left.clone());
                let expanded_right = expand(env, right.clone());
                Rc::new(AST::Equal(expanded_left, expanded_right))
            }
            x => todo!("expand {:?}", x),
        }
    }
}
