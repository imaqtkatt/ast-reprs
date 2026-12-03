//! A flat abstract syntax tree.

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Atom,
    List,
}

#[derive(Clone, Copy, Debug)]
pub struct NodeId(u32);

#[derive(Clone, Copy)]
pub struct Node {
    kind: Kind,
    data: Data,
}

#[derive(Clone, Copy)]
pub union Data {
    atom: u32,
    list: (u32, u32),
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
        self.nodes.push(Node {
            kind: Kind::Atom,
            data: Data { atom: index },
        });
        NodeId(id)
    }

    pub fn add_list(&mut self, exprs: &[NodeId]) -> NodeId {
        let (start, len) = (self.children.len() as u32, exprs.len() as u32);
        self.children.extend_from_slice(exprs);

        let id = self.nodes.len() as u32;
        self.nodes.push(Node {
            kind: Kind::List,
            data: Data { list: (start, len) },
        });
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

    pub fn traverse(&self, root: Node) {
        match root.kind {
            Kind::Atom => {
                let atom = unsafe { root.data.atom };
                println!("Atom: {}", self.atoms[atom as usize])
            }
            Kind::List => {
                let (start, len) = unsafe { root.data.list };
                println!("List");
                let exprs = self.get_list_children(start, len);
                for &node in exprs {
                    let node = self.get_node(node);
                    self.traverse(node);
                }
            }
        }
    }
}
