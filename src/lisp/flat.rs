//! A flat abstract syntax tree.

#[derive(Clone, Copy, Debug)]
pub struct NodeId(u32);

#[derive(Clone, Copy)]
pub enum Node {
    Atom { atom: u32 },
    List { start: u32, len: u32 },
}

pub struct Tree {
    atoms: Vec<String>,
    nodes: Vec<Node>,
    children: Vec<NodeId>,
}

impl Tree {
    pub fn add_atom(&mut self, atom: String) -> NodeId {
        let index = self.atoms.len() as u32;
        self.atoms.push(atom);

        let id = self.nodes.len() as u32;
        self.nodes.push(Node::Atom { atom: index });
        NodeId(id)
    }

    pub fn add_list(&mut self, exprs: &[NodeId]) -> NodeId {
        let (start, len) = (self.children.len() as u32, exprs.len() as u32);
        self.children.extend_from_slice(exprs);

        let id = self.nodes.len() as u32;
        self.nodes.push(Node::List { start, len });
        NodeId(id)
    }

    pub fn get_node(&self, NodeId(id): NodeId) -> Node {
        self.nodes[id as usize]
    }

    pub fn get_atom(&self, atom: u32) -> &str {
        &self.atoms[atom as usize]
    }

    pub fn get_list_children(&self, start: u32, len: u32) -> &[NodeId] {
        &self.children[start as usize..start as usize + len as usize]
    }

    pub fn traverse(&self, root: NodeId) {
        match self.get_node(root) {
            Node::Atom { atom } => {
                println!("Atom: {}", self.atoms[atom as usize])
            }
            Node::List { start, len } => {
                println!("List");
                let exprs = self.get_list_children(start, len);
                exprs.iter().for_each(|&e| self.traverse(e));
            }
        }
    }
}
