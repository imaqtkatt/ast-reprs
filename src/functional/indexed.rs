//! An abstract syntax tree using indexes.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExprId(u32);

#[derive(Clone, Debug)]
pub enum Expr {
    Variable(String),
    Lambda(String, ExprId),
    Application(ExprId, ExprId),
}

#[derive(Debug)]
pub struct ExprArena(Vec<Expr>);

impl ExprArena {
    pub fn alloc(&mut self, expr: Expr) -> ExprId {
        let id = self.0.len() as u32;
        self.0.push(expr);
        ExprId(id)
    }

    pub fn get(&self, ExprId(id): ExprId) -> &Expr {
        &self.0[id as usize]
    }

    pub fn traverse(&self, expr_id: ExprId) {
        match self.get(expr_id) {
            Expr::Variable(name) => println!("Variable: {name}"),
            Expr::Lambda(name, body) => {
                println!("Lambda");
                println!("Variable: {name}");
                self.traverse(*body);
            }
            Expr::Application(function, argument) => {
                println!("Application");
                self.traverse(*function);
                self.traverse(*argument);
            }
        }
    }
}
