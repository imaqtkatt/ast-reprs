//! A flat abstract syntax tree.

#[repr(u8)]
#[derive(Clone, Copy, Debug)]
pub enum ExprTag {
    Variable,
    Lambda,
    Application,
}

#[derive(Clone, Copy)]
pub struct Expr(u32);

impl Expr {
    pub const fn new(tag: ExprTag, payload: u32) -> Self {
        Self((tag as u32) << 29 | payload)
    }

    pub const fn tag(self) -> ExprTag {
        unsafe { std::mem::transmute((self.0 >> 29) as u8) }
    }

    pub const fn payload(self) -> u32 {
        self.0 & 0x1FFFFFFF
    }
}

impl std::fmt::Debug for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:?}@{})", self.tag(), self.payload())
    }
}

pub struct Exprs {
    variables: Vec<String>,
    exprs: Vec<Expr>,
    children: Vec<Expr>,
}

impl Exprs {
    pub fn add_variable(&mut self, variable: String) -> Expr {
        let variable_index = self.variables.len() as u32;
        self.variables.push(variable);

        let variable = Expr::new(ExprTag::Variable, variable_index);
        self.exprs.push(variable);
        variable
    }

    pub fn add_lambda(&mut self, variable: Expr, body: Expr) -> Expr {
        let children = self.children.len() as u32;
        let lambda = Expr::new(ExprTag::Lambda, children);
        self.exprs.push(lambda);
        self.children.extend_from_slice(&[variable, body]);
        lambda
    }

    pub fn add_application(&mut self, function: Expr, argument: Expr) -> Expr {
        let children = self.children.len() as u32;
        let application = Expr::new(ExprTag::Application, children);
        self.exprs.push(application);
        self.children.extend_from_slice(&[function, argument]);
        application
    }

    pub fn traverse(&self, node: Expr) {
        match node.tag() {
            ExprTag::Variable => println!("Variable: {}", self.variables[node.payload() as usize]),
            ExprTag::Lambda => {
                println!("Lambda");
                self.traverse(self.children[(node.payload() + 0) as usize]);
                self.traverse(self.children[(node.payload() + 1) as usize])
            }
            ExprTag::Application => {
                println!("Application");
                self.traverse(self.children[(node.payload() + 0) as usize]);
                self.traverse(self.children[(node.payload() + 1) as usize])
            }
        }
    }
}
