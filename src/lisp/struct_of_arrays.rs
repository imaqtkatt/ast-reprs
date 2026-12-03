//! An abstract syntax tree using SOA.

#[derive(Clone, Copy, Debug)]
pub enum SExprId {
    Atom(AtomId),
    List(ListId),
}

#[derive(Clone, Copy, Debug)]
pub struct AtomId(u32);

#[derive(Clone, Copy, Debug)]
pub struct ListId(u32);

pub struct SExprSOA {
    atoms: Vec<Atom>,
    lists: Vec<List>,
}

pub struct Atom(String);

pub struct List {
    exprs: Vec<SExprId>,
}

impl SExprSOA {
    pub fn alloc_atom(&mut self, atom: Atom) -> AtomId {
        let id = self.atoms.len() as u32;
        self.atoms.push(atom);
        AtomId(id)
    }

    pub fn alloc_list(&mut self, list: List) -> ListId {
        let id = self.lists.len() as u32;
        self.lists.push(list);
        ListId(id)
    }

    pub fn get_atom(&self, AtomId(id): AtomId) -> &Atom {
        &self.atoms[id as usize]
    }

    pub fn get_list(&self, ListId(id): ListId) -> &List {
        &self.lists[id as usize]
    }

    pub fn traverse(&self, sexpr_id: SExprId) {
        match sexpr_id {
            SExprId::Atom(atom_id) => {
                let atom = self.get_atom(atom_id);
                println!("Atom: {}", atom.0)
            }
            SExprId::List(list_id) => {
                let list = self.get_list(list_id);
                println!("List");
                list.exprs.iter().for_each(|&e| self.traverse(e));
            }
        }
    }
}
