//! An abstract syntax tree using indexes.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SExprId(u32);

#[derive(Clone, Debug)]
pub enum SExpr {
    Atom(String),
    List(Vec<SExprId>),
}

pub struct SExprArena(Vec<SExpr>);

impl SExprArena {
    pub fn alloc(&mut self, sexpr: SExpr) -> SExprId {
        let id = self.0.len() as u32;
        self.0.push(sexpr);
        SExprId(id)
    }

    pub fn get(&self, SExprId(id): SExprId) -> &SExpr {
        &self.0[id as usize]
    }

    pub fn traverse(&self, sexpr_id: SExprId) {
        match self.get(sexpr_id) {
            SExpr::Atom(atom) => println!("Atom: {atom}"),
            SExpr::List(sexpr_ids) => {
                sexpr_ids.iter().for_each(|&e| self.traverse(e));
            }
        }
    }
}
