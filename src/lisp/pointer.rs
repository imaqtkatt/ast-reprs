//! An abstract syntax tree using pointers.

#[derive(Clone, Debug)]
pub enum SExpr {
    Atom(String),
    List(Vec<SExpr>),
}

impl SExpr {
    pub fn traverse(&self) {
        match self {
            SExpr::Atom(atom) => println!("Atom: {atom}"),
            SExpr::List(sexprs) => {
                sexprs.iter().for_each(SExpr::traverse);
            }
        }
    }
}
