use std::rc::Rc;

use logic_programming::{
    parser::{AST, parse_string},
    unification::*,
};

#[test]
fn names() {
    let a = Rc::new(AST::Name("a".to_string()));
    let b = Rc::new(AST::Name("b".to_string()));
    let c = Rc::new(AST::Name("c".to_string()));
    let d = Rc::new(AST::Name("d".to_string()));

    let env1 = unify(a.clone(), b.clone());
    assert!(env1.is_none());

    let env2 = unify(a.clone(), a.clone());
    assert!(env2.is_some());

    let env3 = unify(b.clone(), c.clone());
    assert!(env3.is_none());

    let env4 = unify(c.clone(), d.clone());
    assert!(env4.is_none());
}

fn sample1() -> Rc<AST> {
    if let AST::KnowledgeBase(x) = parse_string("D.vater = C").unwrap() {
        x.get(0).unwrap().clone()
    } else {
        panic!("Expected a KnowledgeBase")
    }
}

fn sample2() -> Rc<AST> {
    if let AST::KnowledgeBase(x) = parse_string("k.vater = v").unwrap() {
        x.get(0).unwrap().clone()
    } else {
        panic!("Expected a KnowledgeBase")
    }
}



#[test]
fn variables_assignments() {
    let a = Rc::new(AST::Property(
        Rc::new(AST::Name("a".to_string())),
        Rc::new(AST::Name("b".to_string())),
    ));
    let b = Rc::new(AST::Variable("B".to_string()));
    let c = Rc::new(AST::Name("c".to_string()));
    let d = Rc::new(AST::Variable("D".to_string()));

    let env1 = unify(a.clone(), b.clone()).unwrap();
    let r = format!("{:?}", env1);
    assert_eq!("{\"B\": Property(Name(\"a\"), Name(\"b\"))}", r);

    let x1 = expand(&env1, a.clone());
    let x2 = expand(&env1, b.clone());
    let x3 = format!("{:?}", x1);
    assert_eq!(x3, "Property(Name(\"a\"), Name(\"b\"))");
    assert_eq!(format!("{:?}", x1), format!("{:?}", x2));

    let env2 = unify(b.clone(), b.clone()).unwrap();
    let r = format!("{:?}", env2);
    assert_eq!("{\"B\": Variable(\"B\")}", r);

    let env3 = unify(b.clone(), d.clone()).unwrap();
    let r = format!("{:?}", env3);
    assert_eq!("{\"B\": Variable(\"D\")}", r);

    let env4 = unify(c.clone(), d.clone()).unwrap();
    let r = format!("{:?}", env4);
    assert_eq!("{\"D\": Name(\"c\")}", r);

    let env5 = unify(sample1(), sample2()).unwrap();
    let r = format!("{:?}", env5);
    assert_eq!("{\"D\": Name(\"k\"), \"C\": Name(\"v\")}", r);
}
