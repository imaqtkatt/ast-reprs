//! An abstract syntax tree using pointers.

#[derive(Clone, Debug)]
pub enum Expr {
    Variable(String),
    Lambda(String, Box<Expr>),
    Application(Box<Expr>, Box<Expr>),
}

impl Expr {
    pub fn traverse(&self) {
        match self {
            Expr::Variable(name) => println!("Variable: {name}"),
            Expr::Lambda(name, body) => {
                println!("Lambda");
                println!("Variable: {name}");
                body.traverse();
            }
            Expr::Application(function, argument) => {
                println!("Application");
                function.traverse();
                argument.traverse();
            }
        }
    }
}
